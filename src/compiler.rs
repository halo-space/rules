mod input;
mod json;
mod template;

use std::collections::HashSet;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression;
use crate::limits::Limits;
use crate::model::{Cardinality, Compiled, HitPolicy, Plan, Raw, Typed, compiled, raw, typed};

pub(crate) fn from_json(input: &str, limits: &Limits) -> Result<Plan, Error> {
    from_value(parse_json(input)?, limits)
}

pub(crate) fn parse_json(input: &str) -> Result<Value, Error> {
    json::parse(input).map_err(|source| {
        if source.classify() == serde_json::error::Category::Data {
            Error::new(
                ErrorCode::InvalidSchema,
                format!("invalid JSON Rule IR schema: {source}"),
            )
        } else {
            Error::new(
                ErrorCode::InvalidJson,
                format!("invalid JSON Rule IR: {source}"),
            )
        }
    })
}

pub(crate) fn from_value(value: Value, limits: &Limits) -> Result<Plan, Error> {
    let raw = deserialize(value)?;
    input::validate(&raw)?;
    let typed = normalize(raw)?;
    let compiled = compile(typed, limits)?;

    Ok(build_plan(compiled))
}

fn deserialize(value: Value) -> Result<Raw, Error> {
    serde_json::from_value(value).map_err(|source| {
        Error::new(
            ErrorCode::InvalidSchema,
            format!("invalid JSON Rule IR schema: {source}"),
        )
    })
}

fn normalize(raw: Raw) -> Result<Typed, Error> {
    let crate::model::Raw {
        schema_version: _,
        id,
        version,
        name,
        description,
        mode: _,
        hit_policy,
        imports: _,
        globals: _,
        rules: raw_rules,
        metadata,
    } = raw;
    let _ = (name, description, metadata);
    let hit_policy = parse_hit_policy(hit_policy.as_deref())?;

    let rules = raw_rules
        .into_iter()
        .enumerate()
        .map(|(sequence, rule)| normalize_rule(rule, sequence))
        .collect::<Result<Vec<_>, Error>>()?;

    Ok(Typed {
        id,
        version,
        hit_policy,
        rules,
    })
}

fn normalize_rule(rule: raw::Rule, sequence: usize) -> Result<typed::Rule, Error> {
    let raw::Rule {
        id,
        name,
        description,
        enabled,
        salience,
        agenda_group: _,
        activation_group: _,
        no_loop: _,
        local_params: _,
        when,
        then,
        metadata,
    } = rule;
    let _ = (name, description, metadata);

    let when = when
        .iter()
        .map(|pattern| normalize_pattern(pattern, &id))
        .collect::<Result<Vec<_>, Error>>()?;
    let actions = then
        .iter()
        .map(|action| normalize_action(action, &id))
        .collect::<Result<Vec<_>, Error>>()?;

    Ok(typed::Rule {
        id,
        enabled: enabled.unwrap_or(true),
        salience: salience.unwrap_or_default(),
        sequence,
        when,
        actions,
    })
}

fn parse_hit_policy(hit_policy: Option<&str>) -> Result<HitPolicy, Error> {
    match hit_policy.unwrap_or("all") {
        "all" => Ok(HitPolicy::All),
        "first" => Ok(HitPolicy::First),
        "priority" => Ok(HitPolicy::Priority),
        "unique" => Ok(HitPolicy::Unique),
        other => Err(Error::new(
            ErrorCode::InvalidSchema,
            format!("unknown hit policy: {other}"),
        )),
    }
}

fn normalize_pattern(value: &Value, rule_id: &str) -> Result<typed::Pattern, Error> {
    let pattern: input::Pattern = input::deserialize(value, "pattern", rule_id)?;
    if pattern.fact_type.trim().is_empty() {
        return Err(schema_error("pattern has an empty type", rule_id));
    }
    if !expression::is_identifier(&pattern.binding) {
        return Err(schema_error(
            format!("invalid pattern binding `{}`", pattern.binding),
            rule_id,
        ));
    }

    Ok(typed::Pattern {
        fact_type: pattern.fact_type,
        binding: pattern.binding,
        cardinality: parse_cardinality(pattern.cardinality.as_deref(), rule_id)?,
        where_expr: pattern.where_expr,
    })
}

fn normalize_action(value: &Value, rule_id: &str) -> Result<typed::Action, Error> {
    let action_type = value.get("type").and_then(Value::as_str).ok_or_else(|| {
        Error::new(ErrorCode::UnknownActionType, "action is missing `type`")
            .with_rule_id(rule_id.to_owned())
    })?;
    if !matches!(action_type, "assign" | "event" | "invoke") {
        return Err(Error::new(
            ErrorCode::UnknownActionType,
            format!("unknown action type `{action_type}`"),
        )
        .with_rule_id(rule_id.to_owned()));
    }

    let action: input::Action = input::deserialize(value, "action", rule_id)?;

    match action {
        input::Action::Assign { target, value } => Ok(typed::Action::Assign { target, value }),
        input::Action::Event { name, payload } => {
            validate_name(&name, "event", rule_id)?;
            validate_object(payload.as_ref(), "event payload", rule_id)?;
            Ok(typed::Action::Event { name, payload })
        }
        input::Action::Invoke { name, args } => {
            validate_name(&name, "invoke", rule_id)?;
            validate_object(args.as_ref(), "invoke args", rule_id)?;
            Ok(typed::Action::Invoke { name, args })
        }
    }
}

fn compile(typed: Typed, limits: &Limits) -> Result<Compiled, Error> {
    let rules = typed
        .rules
        .into_iter()
        .map(|rule| {
            let enabled = rule.enabled;
            compile_rule(rule, limits).map(|compiled| (enabled, compiled))
        })
        .collect::<Result<Vec<_>, Error>>()?
        .into_iter()
        .filter_map(|(enabled, rule)| enabled.then_some(rule))
        .collect();

    Ok(Compiled {
        id: typed.id,
        version: typed.version,
        hit_policy: typed.hit_policy,
        rules,
    })
}

fn compile_rule(rule: typed::Rule, limits: &Limits) -> Result<compiled::Rule, Error> {
    let (when, bindings) = compile_patterns(&rule, limits)?;
    let actions = compile_actions(&rule, &bindings, limits)?;

    Ok(compiled::Rule {
        when,
        actions,
        id: rule.id,
        salience: rule.salience,
        sequence: rule.sequence,
    })
}

fn compile_patterns(
    rule: &typed::Rule,
    limits: &Limits,
) -> Result<(Vec<compiled::Pattern>, HashSet<String>), Error> {
    let mut seen_bindings = HashSet::new();
    let mut exposed_bindings = HashSet::new();
    let mut patterns = Vec::with_capacity(rule.when.len());

    for pattern in &rule.when {
        if !seen_bindings.insert(pattern.binding.clone()) {
            return Err(Error::new(
                ErrorCode::DuplicatePatternBinding,
                format!(
                    "duplicate pattern binding `{}` in rule `{}`",
                    pattern.binding, rule.id,
                ),
            )
            .with_rule_id(rule.id.clone()));
        }

        let condition = compile_pattern_condition(
            pattern.where_expr.as_deref(),
            &pattern.binding,
            &exposed_bindings,
            &rule.id,
            limits,
        )?;

        if pattern.cardinality == Cardinality::One {
            exposed_bindings.insert(pattern.binding.clone());
        }

        patterns.push(compiled::Pattern {
            fact_type: pattern.fact_type.clone(),
            binding: pattern.binding.clone(),
            cardinality: pattern.cardinality,
            condition,
        });
    }

    Ok((patterns, exposed_bindings))
}

fn compile_pattern_condition(
    source: Option<&str>,
    binding: &str,
    exposed_bindings: &HashSet<String>,
    rule_id: &str,
    limits: &Limits,
) -> Result<Option<compiled::Condition>, Error> {
    let Some(source) = source else {
        return Ok(None);
    };

    let expr = expression::parse(source, limits)
        .map_err(|error| error.with_rule_id(rule_id.to_owned()))?;
    let references = expression::references(&expr);
    let mut allowed = exposed_bindings.clone();
    allowed.insert(binding.to_owned());
    validate_reference_names(
        &references,
        &allowed,
        ErrorCode::UnknownPatternReference,
        rule_id,
    )?;

    let predicates = expression::split_conjunction(expr)
        .into_iter()
        .map(|expr| {
            if expression::references(&expr)
                .iter()
                .all(|reference| !exposed_bindings.contains(reference))
            {
                compiled::Predicate::Alpha(expr)
            } else {
                compiled::Predicate::Join(expr)
            }
        })
        .collect::<Vec<_>>();
    let lookups = predicates
        .iter()
        .map_while(|predicate| compile_lookup(predicate, binding, exposed_bindings))
        .collect();

    Ok(Some(compiled::Condition {
        predicates,
        lookups,
    }))
}

fn compile_lookup(
    predicate: &compiled::Predicate,
    binding: &str,
    exposed_bindings: &HashSet<String>,
) -> Option<compiled::Lookup> {
    let compiled::Predicate::Join(expr) = predicate else {
        return None;
    };
    let (left, right) = expression::equality_paths(expr)?;

    let (current, previous) = if left.root == binding && exposed_bindings.contains(&right.root) {
        (left, right)
    } else if right.root == binding && exposed_bindings.contains(&left.root) {
        (right, left)
    } else {
        return None;
    };
    if current.fields.is_empty() || previous.fields.is_empty() {
        return None;
    }

    Some(compiled::Lookup {
        current: current.fields.clone(),
        binding: previous.root.clone(),
        previous: previous.fields.clone(),
    })
}

fn compile_actions(
    rule: &typed::Rule,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<Vec<compiled::Action>, Error> {
    rule.actions
        .iter()
        .map(|action| compile_action(rule, action, bindings, limits))
        .collect()
}

fn compile_action(
    rule: &typed::Rule,
    action: &typed::Action,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    match action {
        typed::Action::Assign { target, value } => {
            compile_assign_action(rule, target, value, bindings, limits)
        }
        typed::Action::Event { name, payload } => {
            compile_event_action(rule, name, payload.as_ref(), bindings, limits)
        }
        typed::Action::Invoke { name, args } => {
            compile_invoke_action(rule, name, args.as_ref(), bindings, limits)
        }
    }
}

fn compile_assign_action(
    rule: &typed::Rule,
    target: &str,
    source: &str,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    validate_assign_target(target, bindings, &rule.id)?;
    let value =
        expression::parse(source, limits).map_err(|error| error.with_rule_id(rule.id.clone()))?;
    validate_references(
        &value,
        bindings,
        ErrorCode::UnknownExpressionReference,
        &rule.id,
    )?;

    Ok(compiled::Action::Assign {
        target: target.to_owned(),
        value,
    })
}

fn compile_event_action(
    rule: &typed::Rule,
    name: &str,
    payload: Option<&Value>,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    let payload = payload
        .map(|payload| template::compile(payload, bindings, &rule.id, limits))
        .transpose()?;

    Ok(compiled::Action::Event {
        event: name.to_owned(),
        payload,
    })
}

fn compile_invoke_action(
    rule: &typed::Rule,
    name: &str,
    args: Option<&Value>,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    let args = args
        .map(|args| template::compile(args, bindings, &rule.id, limits))
        .transpose()?;

    Ok(compiled::Action::Invoke {
        name: name.to_owned(),
        args,
    })
}

fn parse_cardinality(value: Option<&str>, rule_id: &str) -> Result<Cardinality, Error> {
    match value.unwrap_or("one") {
        "one" => Ok(Cardinality::One),
        "exists" => Ok(Cardinality::Exists),
        "not" => Ok(Cardinality::Not),
        other => Err(schema_error(
            format!("unknown pattern cardinality `{other}`"),
            rule_id,
        )),
    }
}

fn validate_references(
    expr: &crate::expression::Expr,
    allowed: &HashSet<String>,
    code: ErrorCode,
    rule_id: &str,
) -> Result<(), Error> {
    validate_reference_names(&expression::references(expr), allowed, code, rule_id)
}

fn validate_reference_names(
    references: &[String],
    allowed: &HashSet<String>,
    code: ErrorCode,
    rule_id: &str,
) -> Result<(), Error> {
    for reference in references {
        if !allowed.contains(reference) {
            return Err(
                Error::new(code, format!("unknown expression reference `{reference}`"))
                    .with_rule_id(rule_id.to_owned()),
            );
        }
    }
    Ok(())
}

fn validate_assign_target(
    target: &str,
    bindings: &HashSet<String>,
    rule_id: &str,
) -> Result<(), Error> {
    let mut parts = target.split('.');
    let binding = parts.next().unwrap_or_default();
    let path = parts.collect::<Vec<_>>();
    let targets_envelope = matches!(path.first().copied(), Some("id" | "type"));
    let data_path = path.strip_prefix(&["data"]).unwrap_or(&path);

    if !bindings.contains(binding)
        || data_path.is_empty()
        || path.iter().any(|segment| segment.is_empty())
        || targets_envelope
    {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("invalid assign target `{target}`"),
        )
        .with_rule_id(rule_id.to_owned()));
    }

    Ok(())
}

fn validate_object(value: Option<&Value>, name: &str, rule_id: &str) -> Result<(), Error> {
    if value.is_some_and(|value| !value.is_object()) {
        return Err(schema_error(format!("{name} must be an object"), rule_id));
    }
    Ok(())
}

fn validate_name(value: &str, name: &str, rule_id: &str) -> Result<(), Error> {
    if value.trim().is_empty() {
        return Err(schema_error(format!("{name} name is empty"), rule_id));
    }
    Ok(())
}

fn schema_error(message: impl Into<String>, rule_id: &str) -> Error {
    Error::new(ErrorCode::InvalidSchema, message).with_rule_id(rule_id.to_owned())
}

fn build_plan(compiled: Compiled) -> Plan {
    Plan::new(compiled)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::Limits;
    use crate::model::compiled::{Lookup, Predicate};

    use super::compile_pattern_condition;

    #[test]
    fn classifies_first_pattern_condition_as_alpha() {
        let condition = compile_pattern_condition(
            Some("order.amount >= 5000"),
            "order",
            &HashSet::new(),
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile");

        let condition = condition.expect("condition should exist");
        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Alpha(_)]
        ));
        assert!(condition.lookups.is_empty());
    }

    #[test]
    fn classifies_current_binding_condition_as_alpha() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition = compile_pattern_condition(
            Some("order.amount >= 5000"),
            "order",
            &exposed,
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile");

        let condition = condition.expect("condition should exist");
        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Alpha(_)]
        ));
        assert!(condition.lookups.is_empty());
    }

    #[test]
    fn classifies_constant_condition_as_alpha() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition =
            compile_pattern_condition(Some("true"), "order", &exposed, "rule", &Limits::default())
                .expect("condition should compile");

        let condition = condition.expect("condition should exist");
        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Alpha(_)]
        ));
        assert!(condition.lookups.is_empty());
    }

    #[test]
    fn classifies_previous_binding_condition_as_join() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition = compile_pattern_condition(
            Some("order.userId == user.id && order.amount >= 5000"),
            "order",
            &exposed,
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile");

        let condition = condition.expect("condition should exist");
        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Join(_), Predicate::Alpha(_)]
        ));
        assert_eq!(
            condition.lookups,
            vec![Lookup {
                current: vec!["userId".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["id".to_owned()],
            }]
        );
    }

    #[test]
    fn normalizes_reversed_equality_lookup() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition = compile_pattern_condition(
            Some("user.id == order.userId"),
            "order",
            &exposed,
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile")
        .expect("condition should exist");

        assert_eq!(
            condition.lookups,
            vec![Lookup {
                current: vec!["userId".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["id".to_owned()],
            }]
        );
    }

    #[test]
    fn extracts_leading_composite_equality_lookups_in_source_order() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition = compile_pattern_condition(
            Some("order.tenant == user.tenant && user.key == order.userKey"),
            "order",
            &exposed,
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile")
        .expect("condition should exist");

        assert_eq!(
            condition.lookups,
            vec![
                Lookup {
                    current: vec!["tenant".to_owned()],
                    binding: "user".to_owned(),
                    previous: vec!["tenant".to_owned()],
                },
                Lookup {
                    current: vec!["userKey".to_owned()],
                    binding: "user".to_owned(),
                    previous: vec!["key".to_owned()],
                },
            ]
        );
        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Join(_), Predicate::Join(_)]
        ));
    }

    #[test]
    fn lookup_extraction_stops_at_first_non_indexable_predicate() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition = compile_pattern_condition(
            Some(
                "order.tenant == user.tenant && order.amount >= user.minimum && \
                 order.userKey == user.key",
            ),
            "order",
            &exposed,
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile")
        .expect("condition should exist");

        assert_eq!(
            condition.lookups,
            vec![Lookup {
                current: vec!["tenant".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["tenant".to_owned()],
            }]
        );
        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Join(_), Predicate::Join(_), Predicate::Join(_)]
        ));
    }

    #[test]
    fn keeps_nested_disjunction_as_one_alpha_predicate() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition = compile_pattern_condition(
            Some("order.userId == user.id && (order.vip || order.manual)"),
            "order",
            &exposed,
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile")
        .expect("condition should exist");

        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Join(_), Predicate::Alpha(_)]
        ));
    }

    #[test]
    fn does_not_extract_lookup_after_an_alpha_predicate() {
        let exposed = HashSet::from(["user".to_owned()]);

        let condition = compile_pattern_condition(
            Some("order.active == true && order.userId == user.id"),
            "order",
            &exposed,
            "rule",
            &Limits::default(),
        )
        .expect("condition should compile")
        .expect("condition should exist");

        assert!(matches!(
            condition.predicates.as_slice(),
            [Predicate::Alpha(_), Predicate::Join(_)]
        ));
        assert!(condition.lookups.is_empty());
    }
}
