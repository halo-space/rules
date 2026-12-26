use rules::{
    Engine, Fact,
    error::{Code, Phase},
};
use serde_json::json;

#[test]
fn rules_error_info_round_trips_stable_fields() {
    let engine = Engine::build(json!({
        "schemaVersion":"1.0", "id":"risk_check", "rules":[{
            "id":"risk", "when":[{"type":"order","as":"o","where":"1 / o.qty > 0"}],
            "then":[]
        }]
    }))
    .expect("valid rule");
    let error = engine
        .execute(Fact::new("order", "one", json!({"qty":0})))
        .expect_err("zero denominator");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.location().expect("source").phase(), Phase::Match);
    let info = error.info();
    let value = serde_json::to_value(&info).expect("info should serialize");

    assert_eq!(value["code"], "expression_evaluation");
    assert_eq!(value["message"], "division by zero");
    assert_eq!(value["path"], "rules[0].when[0].where");
    assert_eq!(value["ruleId"], "risk");
    assert_eq!(value["location"]["phase"], "match");
    assert_eq!(value["location"]["path"], "rules[0].when[0].where");

    let decoded: rules::error::Info = serde_json::from_value(value).expect("info should decode");
    assert_eq!(decoded, info);
    assert_eq!(
        serde_json::to_value(decoded).expect("decoded info"),
        json!({
            "code": "expression_evaluation",
            "message": "division by zero",
            "path": "rules[0].when[0].where",
            "ruleId": "risk",
            "location": {"phase": "match", "path": "rules[0].when[0].where"}
        })
    );
}

#[test]
fn a_visit_can_fail_before_the_condition_is_reached() -> Result<(), rules::Error> {
    use rules::observer::{Collector, Event};
    use rules::{Compiler, Limits};

    for mode in ["one", "exists", "not"] {
        for (visits, resource, path) in [
            (0, "matcher candidate visits", "rules[0].when[0]"),
            (1, "function calls", "rules[0].when[0].where"),
        ] {
            let mut limits = Limits::default();
            limits.run.max_visits = visits;
            limits.run.max_calls = 0;
            let mut compiler = Compiler::with_limits(limits);
            compiler.register("probe", 1, |_| panic!("call budget exhausted"))?;
            let engine = compiler.compile(json!({
                "schemaVersion":"1.0","id":"risk","rules":[{
                    "id":"inspect","when":[{"type":"order","as":"o","mode":mode,
                    "where":"o.skip || probe(o.id)"}],"then":[]
                }]
            }))?;
            let order = || Fact::new("order", "one", json!({"skip":false}));
            let error = engine.execute(order()).unwrap_err();
            let snapshot = error.info();
            assert_eq!(snapshot.path(), Some(path));
            assert_eq!(snapshot.rule_id(), Some("inspect"));
            assert_eq!(snapshot.code(), Code::ResourceLimitExceeded);
            let location = snapshot.location().unwrap();
            assert_eq!(
                (location.phase(), location.path()),
                (Phase::Limit, resource)
            );

            let mut log = Collector::new();
            assert_eq!(
                engine.execute_with_observer(order(), &mut log).unwrap_err(),
                error
            );
            assert!(
                matches!(log.events(), [Event::Start {..}, Event::Error {message}]
                if message == &error.to_string())
            );
            let failure = engine.explain(order()).unwrap_err();
            assert_eq!(*failure.error, error);
            assert_eq!(failure.steps.len(), 1);
            assert_eq!(failure.steps[0].bindings, None);
        }
    }
    Ok(())
}
