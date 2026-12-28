mod errors;
mod factories;

use flows::{
    Error, Registry, Runner,
    inspect::{self, Check},
};
use serde_json::{Value, json};

fn graph() -> Value {
    json!({
        "id": "documents", "entry": "split",
        "nodes": [
            {"id": "result", "kind": "sink", "join": ["right", "left"]},
            {"id": "left", "kind": "task", "config": {}},
            {"id": "split", "kind": "start", "unhandled": ["skip", "failed"]},
            {"id": "right", "kind": "task", "config": null}
        ],
        "edges": [
            {"from": "left", "route": "done", "to": "result"},
            {"from": "split", "route": "go", "to": "left"},
            {"from": "right", "route": "done", "to": "result"},
            {"from": "split", "route": "go", "to": "right"}
        ]
    })
}

fn registry() -> Result<Registry, Error> {
    let mut registry = Registry::new();
    registry.bind("sink", [], |_, _| panic!("sink was called"))?;
    registry.bind("task", ["done"], |_, _| panic!("task was called"))?;
    registry.bind("start", ["failed", "go", "other", "skip"], |_, _| {
        panic!("start was called")
    })?;
    Ok(registry)
}

#[test]
fn without_registry_only_declared_wiring_is_known() -> Result<(), Error> {
    let mut input = graph();
    input["nodes"][1]["config"] = json!({"credential": "secret"});
    let preview = inspect::graph(input.to_string(), None)?;
    assert!(
        preview
            .nodes
            .iter()
            .all(|node| node.check == Check::Unchecked)
    );
    assert_eq!(preview, inspect::graph(input.clone(), None)?);
    let wire = serde_json::to_value(&preview).unwrap();
    assert_eq!(wire["edges"], input["edges"]);
    assert_eq!(
        wire["nodes"][2],
        json!({
            "id": "split", "kind": "start", "join": [],
            "unhandled": ["skip", "failed"], "status": "unchecked"
        })
    );
    assert!(!wire.to_string().contains("config"));
    assert!(!format!("{preview:?}").contains("secret"));
    Ok(())
}

#[test]
fn fixed_routes_exits_and_join_preserve_their_own_orders() -> Result<(), Error> {
    let registry = registry()?;
    let input = graph();
    let preview = inspect::graph(input.clone(), &registry)?;
    assert_eq!(preview, inspect::graph(input.to_string(), &registry)?);
    assert_eq!(preview.id, "documents");
    assert_eq!(preview.entry, "split");
    assert!(!preview.strict);
    let wire = serde_json::to_value(&preview).unwrap();
    assert_eq!(wire["edges"], input["edges"]);
    assert_eq!(
        wire["nodes"][0],
        json!({
            "id": "result", "kind": "sink", "join": ["right","left"], "unhandled": [],
            "status": "checked", "routes": [], "exits": []
        })
    );
    assert_eq!(
        wire["nodes"][2],
        json!({
            "id": "split", "kind": "start", "join": [], "unhandled": ["skip","failed"],
            "status": "checked", "routes": ["failed","go","other","skip"],
            "exits": ["failed","other","skip"]
        })
    );
    let Check::Checked { routes: left, .. } = preview.nodes[1].check else {
        panic!()
    };
    let Check::Checked { routes: right, .. } = preview.nodes[3].check else {
        panic!()
    };
    assert!(std::ptr::eq(left, right));
    Runner::build(input, &registry)?;
    Ok(())
}
