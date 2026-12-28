//! Preview an order approval graph before building any decision component.
use flows::{
    Outcome, Registry, decision,
    inspect::{self, Check},
};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = json!({
        "id": "orders", "entry": "approval", "strict": true,
        "nodes": [
            {"id": "approval", "kind": "decision", "unhandled": ["unmatched"],
             "config": {"rules": {
                 "id": "orders", "schemaVersion": "1.0",
                 "rules": [{"id": "large", "when": [
                     {"type": "order", "as": "o", "where": "o.amount >= 1000"}
                 ], "then": []}]
             }}},
            {"id": "review", "kind": "finish"}
        ],
        "edges": [{"from": "approval", "route": "matched", "to": "review"}]
    })
    .to_string();

    // An editor can validate the definition before the host supplies a registry.
    inspect::graph(&source, None)?;

    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.bind("finish", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let graph = inspect::graph(&source, &registry)?;
    assert_eq!(graph.nodes[0].check, Check::Deferred);
    assert!(matches!(graph.nodes[1].check, Check::Checked { .. }));
    println!("{}", serde_json::to_string_pretty(&graph)?);
    Ok(())
}
