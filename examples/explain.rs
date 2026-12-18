use rules::{Engine, Fact, explain::Reason};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"{
        "schemaVersion":"1.0", "id":"orders", "policy":"first",
        "rules":[
            {"id":"review","rank":10,"when":[{"type":"order","as":"o","where":"o.amount >= 100"}],
             "then":[{"type":"event","event":"review","payload":{"order":"{{o.id}}"}}]},
            {"id":"fallback","when":[{"type":"order","as":"o"}],"then":[]},
            {"id":"refund","when":[{"type":"refund","as":"r"}],"then":[]}
        ]
    }"#;
    // A definition editor can validate without any facts.
    Engine::validate(source)?;
    let engine = Engine::from_json(source)?;
    let plan = engine.inspect();
    assert_eq!(plan.rules[0].patterns[0].deps.reads, ["o.amount"]);
    println!("{}", serde_json::to_string_pretty(&plan)?);

    let report = engine.explain(Fact::new("order", "o-7", json!({"amount":120})))?;
    assert_eq!(report.reached(), 3);
    assert_eq!(report.decision.events[0].rule_id, "review");
    assert_eq!(report.decision.events[0].payload["order"], "o-7");
    assert_eq!(report.rules[1].reason, Some(Reason::Policy));
    assert_eq!(report.rules[2].reason, Some(Reason::NoFacts));
    println!("{}", serde_json::to_string_pretty(&report.rules)?);

    // An interrupted comparison has a position and no completed binding count.
    let failure = engine
        .explain(Fact::new("order", "bad", json!({"amount":false})))
        .expect_err("invalid comparison");
    assert_eq!(failure.error.path(), Some("rules[0].when[0].where"));
    assert_eq!(failure.steps[0].bindings, None);
    println!("{} {:?}", failure.error, failure.steps);
    Ok(())
}
