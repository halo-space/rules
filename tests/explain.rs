use rules::{Engine, Fact, Limits, Mode, Policy, error::Code, explain::Reason};
use serde_json::{Value, json};

fn orders() -> Vec<Fact> {
    vec![
        Fact::new("order", "a", json!({"amount":5})),
        Fact::new("order", "b", json!({"amount":20})),
    ]
}

fn source(policy: &str) -> String {
    json!({"schemaVersion":"1.0","id":"orders","policy":policy,"rules":[
        {"id":"low","rank":1,"when":[{"type":"order","as":"o"}],"then":[]},
        {"id":"off","enabled":false,"rank":99,"when":[{"type":"order","as":"o"}],"then":[]},
        {"id":"high","rank":10,"when":[{"type":"order","as":"o"}],
         "then":[{"type":"assign","target":"o.seen","value":"true"}]}
    ]})
    .to_string()
}

#[test]
fn first_reports_partial_and_full_policy_skips_in_source_order()
-> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine::from_json(source("first"))?;
    let report = engine.explain(orders())?;
    assert_eq!(report.decision, engine.execute(orders())?);
    assert_eq!(report.policy, Policy::First);
    assert_eq!(report.decision.stats.rules, 2);
    assert_eq!(report.decision.matched[0].bindings["o"].id, "a");
    let rules = &report.rules;
    assert_eq!(
        (rules[0].id, rules[0].hits, rules[0].selected),
        ("low", 2, 0)
    );
    assert_eq!(rules[0].reason, Some(Reason::Policy));
    assert_eq!(rules[1].reason, Some(Reason::Disabled));
    assert_eq!(rules[1].patterns.len(), 0);
    assert_eq!(
        (rules[2].id, rules[2].hits, rules[2].selected),
        ("high", 2, 1)
    );
    assert_eq!(rules[2].reason, Some(Reason::Policy));
    assert_eq!(rules[2].index, 2);
    assert_eq!(rules[2].rank, 10);
    assert_eq!(report.decision.updates.len(), 1);
    Ok(())
}

#[test]
fn priority_and_all_preserve_the_normal_decision() -> Result<(), Box<dyn std::error::Error>> {
    for policy in ["priority", "all"] {
        let engine = Engine::from_json(source(policy))?;
        let report = engine.explain(orders())?;
        assert_eq!(report.decision, engine.execute(orders())?);
        assert_eq!(
            report.rules[0].reason,
            (policy == "priority").then_some(Reason::Policy)
        );
        assert_eq!(report.rules[2].reason, None);
        assert_eq!(report.rules[2].selected, 2);
    }
    Ok(())
}

#[test]
fn explains_the_first_empty_stage_including_quantified_patterns()
-> Result<(), Box<dyn std::error::Error>> {
    let source = json!({"schemaVersion":"1.0","id":"stops","rules":[
        {"id":"missing","when":[{"type":"payment","as":"p","mode":"exists"},
            {"type":"order","as":"o","where":"1 / 0 > 0"}],"then":[]},
        {"id":"filter","when":[{"type":"order","as":"o","where":"o.amount > 100"}],"then":[]},
        {"id":"not","when":[{"type":"order","as":"o","mode":"not","where":"o.amount == 5"}],"then":[]},
        {"id":"join","when":[{"type":"order","as":"o"},
            {"type":"order","as":"other","where":"other.id == o.id && other.amount < 0"}],"then":[]},
        {"id":"kept","when":[{"type":"order","as":"o"},
            {"type":"payment","mode":"not","as":"p"}],"then":[]}
    ]});
    let engine = Engine::from_json(source.to_string())?;
    let report = engine.explain(orders())?;
    assert_eq!(report.decision, engine.execute(orders())?);
    let rows = &report.rules;
    assert_eq!(rows[0].reason, Some(Reason::NoFacts));
    assert_eq!(rows[0].patterns.len(), 1);
    assert_eq!(rows[0].patterns[0].mode, Mode::Exists);
    assert_eq!(rows[1].reason, Some(Reason::NoMatch));
    assert_eq!(rows[2].reason, Some(Reason::Excluded));
    assert_eq!(rows[3].reason, Some(Reason::NoMatch));
    assert_eq!(rows[3].patterns[0].bindings, 2);
    assert_eq!(rows[3].patterns[1].bindings, 0);
    assert_eq!(rows[3].patterns[1].candidates, 2);
    assert_eq!(rows[4].reason, None);
    assert_eq!(rows[4].hits, 2);
    assert_eq!(rows[4].patterns[1].candidates, 0);
    let encoded = serde_json::to_value(report)?;
    assert_eq!(encoded["rules"][0]["reason"], "noFacts");
    assert_eq!(encoded["rules"][4]["patterns"][1]["mode"], "not");
    Ok(())
}

#[test]
fn explanation_propagates_errors_without_partial_results() -> Result<(), Box<dyn std::error::Error>>
{
    let mut bad: Value = serde_json::from_str(&source("all"))?;
    bad["rules"][2]["then"][0]["value"] = json!("1 / 0");
    for (engine, code) in [
        (Engine::from_json(source("unique"))?, Code::PolicyConflict),
        (
            Engine::from_json(bad.to_string())?,
            Code::ExpressionEvaluation,
        ),
        (
            Engine::from_json_with_limits(
                source("first"),
                Limits {
                    max_decision_bytes: 1,
                    ..Limits::default()
                },
            )?,
            Code::ResourceLimitExceeded,
        ),
        (
            Engine::from_json_with_limits(
                source("first"),
                Limits {
                    max_visits: 0,
                    ..Limits::default()
                },
            )?,
            Code::ResourceLimitExceeded,
        ),
    ] {
        let failure = engine.explain(orders()).expect_err("run must fail");
        assert_eq!(failure.steps[0].rule, 0);
        assert_eq!(failure.steps[0].pattern, 0);
        assert!(failure.steps.len() <= 2);
        let error = *failure.error;
        assert_eq!(error.code(), &code);
        assert_eq!(
            error,
            engine.execute(orders()).expect_err("same run must fail")
        );
    }
    Ok(())
}

#[test]
fn empty_and_disabled_plans_have_no_active_steps() -> Result<(), Box<dyn std::error::Error>> {
    for rules in [
        json!([]),
        json!([{"id":"off","enabled":false,"when":[{"type":"a","as":"a"}],"then":[]}]),
    ] {
        let input = json!({"schemaVersion":"1.0","id":"empty","rules":rules});
        let engine = Engine::from_json(input.to_string())?;
        let report = engine.explain(Vec::new())?;
        assert_eq!(report.decision.matched.len(), 0);
        assert_eq!(report.rules.len(), engine.inspect().disabled.len());
        assert!(
            report
                .rules
                .iter()
                .all(|r| r.reason == Some(Reason::Disabled))
        );
    }
    Ok(())
}

#[test]
fn declared_patterns_include_skipped_stages_but_explanations_do_not()
-> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine::from_value(json!({"schemaVersion":"1.0","id":"counts","rules":[
        {"id":"off","enabled":false,"when":[{"type":"order","as":"d"}],"then":[]},
        {"id":"on","when":[{"type":"order","as":"o","where":"false"},
            {"type":"order","as":"p","where":"1 / 0 > 0"}],"then":[]}
    ]}))?;
    let report = engine.explain(orders())?;
    assert_eq!(report.decision, engine.execute(orders())?);
    assert_eq!(report.decision.stats.patterns, 2);
    assert_eq!(report.reached(), 1);
    assert_eq!(report.rules[1].patterns[0].bindings, 0);
    Ok(())
}

#[test]
fn interrupted_patterns_keep_only_reached_positions_and_the_original_error() {
    use rules::explain::Step;
    let engine = Engine::from_value(json!({"schemaVersion":"1.0","id":"steps","rules":[
        {"id":"off","enabled":false,"when":[{"type":"order","as":"d"}],"then":[]},
        {"id":"on","when":[{"type":"order","as":"o"},
            {"type":"order","as":"p","where":"p.amount / 0 > 0"},
            {"type":"order","as":"q"}],"then":[]}
    ]}))
    .expect("valid rules");
    let failure = engine.explain(orders()).expect_err("division by zero");
    assert_eq!(
        *failure.error,
        engine.execute(orders()).expect_err("same error")
    );
    assert_eq!(
        failure.steps,
        [
            Step {
                rule: 1,
                pattern: 0,
                candidates: 2,
                bindings: Some(2)
            },
            Step {
                rule: 1,
                pattern: 1,
                candidates: 2,
                bindings: None
            },
        ]
    );
    let duplicate = orders().remove(0);
    let failure = engine
        .explain(vec![duplicate.clone(), duplicate])
        .expect_err("duplicate");
    assert_eq!(failure.error.code(), &Code::DuplicateFactId);
    assert_eq!(failure.steps.len(), 0);
}
