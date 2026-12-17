use rules::error::Phase;
use rules::observer::Event;
use rules::{Collector, Compiler, Engine, Fact, Stats};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _stats = Stats::default();
    let _phase = Phase::Compile;
    let _event = Event::Error {
        message: "consumer check".to_owned(),
    };
    let mut collector = Collector::new();
    let engine = Engine::from_json(r#"{"schemaVersion":"1.0","id":"consumer","rules":[]}"#)?;
    let _decision =
        engine.execute_with_observer(Fact::new("item", "item-1", json!({})), &mut collector)?;
    let mut compiler = Compiler::new();
    compiler.register("allowed", 1, |args| Ok(args[0].clone()))?;
    let input = r#"{"schemaVersion":"1.0","id":"app","rules":[
        {"id":"active","when":[{"type":"item","as":"i","where":"allowed(i.active)"}],"then":[]}
    ]}"#;
    compiler.validate(input)?;
    let engine = compiler.compile(input)?;
    let plan: rules::inspect::Plan<'_> = engine.inspect();
    assert_eq!(plan.rules[0].patterns[0].deps.calls, ["allowed"]);
    let report = engine.explain(Fact::new("item", "item-2", json!({"active":false})))?;
    assert_eq!(
        report.rules[0].reason,
        Some(rules::explain::Reason::NoMatch)
    );
    Ok(())
}
