use rules::error::Phase;
use rules::observer::Event;
use rules::{Collector, Engine, Fact, Stats};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _stats = Stats::default();
    let _phase = Phase::Compile;
    let _event = Event::Error {
        message: "consumer check".to_owned(),
    };
    let mut collector = Collector::new();
    let engine = Engine::from_json(
        r#"{"schemaVersion":"1.0","id":"consumer","rules":[]}"#,
    )?;
    let _decision = engine.execute_with_observer(
        Fact::new("item", "item-1", json!({})),
        &mut collector,
    )?;
    Ok(())
}
