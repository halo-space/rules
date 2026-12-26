//! Tenant event routing. Delivery and archiving remain host responsibilities.
use flows::{Message, Outcome, Registry, Runner, decision};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.bind("sink", [], |ctx, message| {
        Box::pin(async move {
            let (payload, mut metadata) = message.into_parts();
            metadata.insert("route".into(), json!(ctx.id()));
            Ok(Outcome::Complete(Message::with_metadata(payload, metadata)))
        })
    })?;
    let runner = Runner::build(
        r#"{"id":"events","entry":"route","strict":true,"nodes":[
      {"id":"route","kind":"decision","config":{"rules":{"schemaVersion":"1.0","id":"events","rules":[
        {"id":"important","when":[{"type":"event","as":"e","where":"e.level == 'high'"}],"then":[]}]}}},
      {"id":"notify","kind":"sink"},{"id":"archive","kind":"sink"}],
      "edges":[{"from":"route","to":"notify","route":"matched"},{"from":"route","to":"archive","route":"unmatched"}]}"#,
        &registry,
    )?;
    for (id, level, expected) in [("evt-1", "high", "notify"), ("evt-2", "low", "archive")] {
        let message = Message::with_metadata(
            json!([{"type":"event","id":id,"data":{"level":level}}]),
            [("tenant".into(), json!("shop"))].into(),
        );
        let output = pollster::block_on(runner.run(message))?;
        assert_eq!(
            output.completions()[0].message().metadata()["route"],
            expected
        );
        println!("{id} -> {expected}");
    }
    Ok(())
}
