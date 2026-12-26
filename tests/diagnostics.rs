use rules::error::Phase;
use rules::{Compiler, Engine, Error, Fact, error::Code};
use serde_json::{Value, json};

fn compile(rule: &Value) -> Result<Engine, Error> {
    Engine::build(
        json!({"schemaVersion":"1.0","id":"diagnostics","rules":[
            {"id":"disabled","enabled":false,"when":[{"type":"order","as":"o"}],"then":[]},
            rule
        ]})
        .to_string(),
    )
}

fn assert_location(error: &Error, phase: Phase, path: &str) {
    let location = error.location().expect("structured location");
    assert_eq!(location.phase(), phase);
    assert_eq!(location.path(), path);
    assert_eq!(error.path(), Some(path));
}

#[test]
fn compile_and_match_errors_keep_source_indices() {
    let mut rule = json!({"id":"check","when":[
        {"type":"order","as":"o"},
        {"type":"order","as":"p","where":"typo.qty > 0"}
    ],"then":[]});
    for condition in ["typo.qty > 0", "p.qty +"] {
        rule["when"][1]["where"] = json!(condition);
        let error = compile(&rule).expect_err("invalid condition");
        assert_eq!(error.rule_id(), Some("check"));
        assert_location(&error, Phase::Compile, "rules[1].when[1].where");
    }
    rule["when"][1]["where"] = json!("p.qty > 0");
    let engine = compile(&rule).unwrap();
    let error = engine
        .execute(Fact::new("order", "o1", json!({"qty":true})))
        .unwrap_err();
    assert_location(&error, Phase::Match, "rules[1].when[1].where");
    let error = engine
        .execute(vec![
            Fact::new("order", "o1", json!({})),
            Fact::new("order", "o2", json!([])),
        ])
        .unwrap_err();
    assert_location(&error, Phase::Fact, "facts[1].data");
}

#[test]
fn errors_point_to_the_failing_var_even_in_a_dependency_chain() {
    let mut rule = json!({"id":"check","vars":[
        {"name":"unit","expression":"o.total / o.qty"},
        {"name":"large","expression":"unit > 10"}
    ],"when":[{"type":"order","as":"o","where":"large"}],"then":[]});
    let fact = Fact::new("order", "o1", json!({"qty":0,"total":10}));
    // The failing read can be the only pending frame or nested under a guard.
    for condition in ["unit", "large", "o.qty == 0 && large"] {
        rule["when"][0]["where"] = json!(condition);
        let error = compile(&rule).unwrap().execute(fact.clone()).unwrap_err();
        assert_location(&error, Phase::Match, "rules[1].vars[0].expression");
    }
    rule["when"][0]["where"] = json!("true");
    rule["then"] = json!([{"type":"assign","target":"o.big","value":"large"}]);
    let error = compile(&rule).unwrap().execute(fact).unwrap_err();
    assert_location(&error, Phase::Action, "rules[1].vars[0].expression");
    rule["vars"][0]["expression"] = json!("later.qty");
    let error = compile(&rule).unwrap_err();
    assert_location(&error, Phase::Compile, "rules[1].vars[0].expression");
}

#[test]
fn invalid_targets_fail_before_execution_even_when_disabled() {
    for target in [
        "o.price + 1",
        "o.total-fee",
        "o?.value",
        "o['id']",
        "o['type']",
        "o['data']",
        "(o.price)",
        "o.items[abc]",
        "o.items[]",
        "o.items[-1]",
        "o.items[+1]",
        "o.items[0]x",
        "o.items]",
        "o.items[0",
        "o.items.[0]",
        "o.id[0]",
        "o.data[0]",
        "o.items[18446744073709551616]",
    ] {
        let rule = json!({"id":"set","enabled":false,"when":[{"type":"order","as":"o"}],
            "then":[{"type":"assign","target":target,"value":"1"}]});
        let error = compile(&rule).expect_err(target);
        assert_eq!(error.code(), Code::ActionTargetNotFound);
        assert_eq!(error.rule_id(), Some("set"));
        assert_location(&error, Phase::Compile, "rules[1].then[0].target");
    }
}

#[test]
fn compiled_indexes_check_the_current_container_and_keep_the_original_path() {
    let rule = json!({"id":"set","when":[{"type":"order","as":"o"}],
        "then":[{"type":"assign","target":"o.data.items[0][1]","value":"9"}]});
    let engine = compile(&rule).unwrap();
    let decision = engine
        .execute(Fact::new("order", "x", json!({"items":[[1,2]]})))
        .unwrap();
    assert_eq!(decision.facts[0].data["items"][0][1], 9);
    assert_eq!(decision.updates[0].path, "o.data.items[0][1]");
    let error = engine
        .execute(Fact::new("order", "x", json!({"items":[[1]]})))
        .unwrap_err();
    assert_location(&error, Phase::Action, "rules[1].then[0]");
}

#[test]
fn var_declarations_reject_collisions_and_invalid_dependencies() {
    for (name, expr, code, field) in [
        ("o", "1", Code::InvalidSchema, "name"),
        ("not-valid", "1", Code::InvalidSchema, "name"),
        ("previous", "1", Code::InvalidSchema, "name"),
        ("new", " ", Code::InvalidSchema, "expression"),
        (
            "new",
            "later",
            Code::UnknownExpressionReference,
            "expression",
        ),
        ("new", "new", Code::UnknownExpressionReference, "expression"),
        ("new", "p.qty", Code::UnknownPatternReference, "expression"),
    ] {
        let rule = json!({"id":"check","vars":[
            {"name":"previous","expression":"1"},
            {"name":name,"expression":expr},
            {"name":"later","expression":"1"}
        ],"when":[{"type":"order","as":"o","where":"new > 0"},{"type":"payment","as":"p"}],"then":[]});
        let error = compile(&rule).expect_err("invalid var declaration");
        assert_eq!(error.code(), code);
        assert_location(&error, Phase::Compile, &format!("rules[1].vars[1].{field}"));
    }
}

#[test]
fn payload_errors_distinguish_the_literal_from_the_expression() {
    for (field, value) in [("value", json!(42)), ("expression", json!("42"))] {
        let input = json!({"schemaVersion":"1.0","id":"config","rules":[],
            "payloads":[{"name":"threshold","type":"boolean",field:value}]});
        let error = Engine::build(input.to_string()).expect_err("wrong payload type");
        assert_location(&error, Phase::Compile, &format!("payloads[0].{field}"));
    }
}

#[test]
fn fact_limit_preserves_the_resource_and_input_path() {
    let input = json!({"schemaVersion":"1.0","id":"size","rules":[]});
    let mut limits = rules::Limits::default();
    limits.run.max_fact_bytes = 2;
    let engine = Compiler::with_limits(limits)
        .compile(input.to_string())
        .expect("valid rules");
    let error = engine
        .execute(vec![
            Fact::new("order", "a", json!({})),
            Fact::new("order", "b", json!({"x":1})),
        ])
        .expect_err("oversized data");
    let location = error.location().expect("limit location");
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), "fact bytes");
    assert_eq!(error.path(), Some("facts[1].data"));
}

#[test]
fn templates_keep_keys_indexes_and_the_original_rule() {
    for (kind, field) in [("event", "payload"), ("invoke", "args")] {
        for (expr, phase) in [
            ("{{unknown.value}}", Phase::Compile),
            ("bad {{o.amount + }}", Phase::Compile),
            ("{{o.amount / 0}}", Phase::Action),
            ("value={{o.amount / 0}}", Phase::Action),
        ] {
            let mut action = if kind == "event" {
                json!({"type":"event","event":"seen"})
            } else {
                json!({"type":"invoke","name":"send"})
            };
            action[field] = json!({"detail":[{"a.b":{"price":expr}}]});
            let result = compile(&json!({"id":"check","when":[{"type":"order","as":"o"}],
                "then":[{"type":"event","event":"first"},action]}));
            let error = if phase == Phase::Compile {
                result.expect_err("invalid template")
            } else {
                result
                    .expect("valid expression")
                    .execute(Fact::new("order", "a", json!({"amount":10})))
                    .expect_err("division")
            };
            assert_eq!(error.rule_id(), Some("check"));
            assert_location(
                &error,
                phase,
                &format!(r#"rules[1].then[1].{field}.detail[0]["a.b"].price"#),
            );
        }
    }
}

#[test]
fn template_budget_and_variable_locations_are_preserved() {
    let mut rule = json!({"id":"vars","when":[{"type":"order","as":"o"}],
        "vars":[{"name":"price","expression":"o.amount / 0"}],
        "then":[{"type":"event","event":"fee","payload":{"detail":[{"price":"{{price}}"}]}}]});
    let error = compile(&rule)
        .expect("valid rule")
        .execute(Fact::new("order", "a", json!({"amount":1})))
        .expect_err("bad variable");
    assert_location(&error, Phase::Action, "rules[1].vars[0].expression");

    rule["then"][0]["payload"]["detail"][0]["price"] = json!("{{o.amount + 1}}");
    rule["vars"] = json!([]);
    let mut limits = rules::Limits::default();
    limits.compile.max_expression_bytes = 3;
    let err = Compiler::with_limits(limits)
        .compile(json!({"schemaVersion":"1.0","id":"templates","rules":[rule]}))
        .expect_err("expression bytes");
    let location = err.location().expect("limit");
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), "expression bytes");
    assert_eq!(err.path(), Some("rules[0].then[0].payload.detail[0].price"));
}

#[test]
fn rule_order_determines_the_first_error() -> Result<(), Error> {
    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"errors","rules":[
        {"id":"first","when":[{"type":"order","as":"o","where":"o.first"}],"then":[]},
        {"id":"second","rank":10,"when":[{"type":"order","as":"o","where":"o.second"}],"then":[]}
    ]}))?;
    let a = Fact::new("order", "a", json!({"first":false,"second":1}));
    let b = Fact::new("order", "b", json!({"first":1,"second":false}));
    let error = engine
        .execute(vec![a.clone(), b])
        .expect_err("first rule fails on b");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.rule_id(), Some("first"));
    assert_location(&error, Phase::Match, "rules[0].when[0].where");

    let error = engine.execute(a).expect_err("only second rule fails");
    assert_eq!(error.rule_id(), Some("second"));
    assert_location(&error, Phase::Match, "rules[1].when[0].where");
    Ok(())
}
