use flows::{
    Completion, Error, Limits, Message, Registry, Runner,
    error::{Code, Info},
};
use serde_json::{Value, json};

use super::{Calls, graph, register};

fn failure(value: &Value, registry: &Registry) -> Error {
    let error = Runner::build(value.to_string(), registry).unwrap_err();
    let owned = Runner::build_with(value.clone(), registry, Limits::default()).unwrap_err();
    assert_eq!(error, owned);
    assert_eq!(error.step(), None);
    let wire = serde_json::to_vec(&error.info()).unwrap();
    assert_eq!(serde_json::from_slice::<Info>(&wire).unwrap(), error.info());
    error
}

#[test]
fn invalid_exits_on_late_nodes_never_invoke_factories() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    register(&mut registry, "sink", &calls)?;

    for strict in [false, true] {
        for (node, labels, id, path, reason) in [
            (
                1,
                json!(["done", "done"]),
                "end",
                "nodes[1].unhandled[1]",
                "duplicate",
            ),
            (
                1,
                json!(["other", "other", " "]),
                "end",
                "nodes[1].unhandled[1]",
                "duplicate",
            ),
            (
                1,
                json!(["done", ""]),
                "end",
                "nodes[1].unhandled[1]",
                "non-empty",
            ),
            (
                1,
                json!([" bad"]),
                "end",
                "nodes[1].unhandled[0]",
                "trimmed",
            ),
            (
                2,
                json!(["ok", "bad\t", "parse"]),
                "start",
                "nodes[2].unhandled[1]",
                "trimmed",
            ),
            (
                2,
                json!(["other", "parse"]),
                "start",
                "nodes[2].unhandled[1]",
                "connected",
            ),
        ] {
            let mut value = graph();
            value["strict"] = json!(strict);
            value["nodes"][node]["unhandled"] = labels;
            let error = failure(&value, &registry);
            assert_eq!(error.code(), Code::InvalidDefinition);
            assert_eq!(error.node(), Some(id));
            assert_eq!(error.path(), Some(path));
            assert!(error.message().contains(reason), "{error}");
            assert!(calls.lock().unwrap().is_empty());
        }
    }
    Ok(())
}

#[test]
fn joins_precede_exits_which_precede_lookup_and_configuration() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    let mut value = graph();
    value["nodes"][0]["config"] = Value::Null;
    value["nodes"][1]["unhandled"] = json!(["done", "done"]);
    value["nodes"][2]["unhandled"] = json!(["parse"]);
    value["nodes"][2]["join"] = json!(["end"]);
    let error = failure(&value, &registry);
    assert_eq!(error.path(), Some("nodes[2].join"));

    value["nodes"][2].as_object_mut().unwrap().remove("join");
    let error = failure(&value, &registry);
    assert_eq!(error.path(), Some("nodes[1].unhandled[1]"));
    assert_eq!(error.code(), Code::InvalidDefinition);

    register(&mut registry, "sink", &calls)?;
    value["nodes"][1]["unhandled"] = json!(["done"]);
    let error = failure(&value, &registry);
    assert_eq!(error.path(), Some("nodes[2].unhandled[0]"));
    assert!(calls.lock().unwrap().is_empty());

    value["nodes"][2]["unhandled"] = json!([]);
    let error = Runner::build(value, &registry).unwrap_err();
    assert_eq!(error.path(), Some("nodes[0].config"));
    assert_eq!(calls.lock().unwrap().len(), 1);
    Ok(())
}

#[test]
fn component_checks_stop_at_the_failing_factory() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    let mut value = graph();
    value["nodes"][0]["unhandled"] = json!(["other"]);
    assert_eq!(failure(&value, &registry).code(), Code::UnknownComponent);
    assert!(calls.lock().unwrap().is_empty());

    register(&mut registry, "sink", &calls)?;
    for (config, path, code) in [
        ("different", "edges[1].route", Code::UnsupportedRoute),
        ("save", "nodes[0].unhandled[0]", Code::InvalidDefinition),
    ] {
        value["nodes"][0]["config"] = json!(config);
        let error = Runner::build(value.clone(), &registry).unwrap_err();
        assert_eq!(error.code(), code);
        assert_eq!(error.path(), Some(path));
        assert_eq!(error.node(), Some("middle"));
        assert_eq!(
            calls.lock().unwrap().drain(..).collect::<Vec<_>>(),
            [("task", json!(config))]
        );
    }
    value["nodes"][0]["unhandled"] = json!([]);
    value["nodes"][1]["unhandled"] = json!([]);
    let error = Runner::build(value, &registry).unwrap_err();
    assert_eq!(error.path(), Some("nodes[1].unhandled"));
    assert_eq!(calls.lock().unwrap().len(), 2);
    Ok(())
}

#[test]
fn only_outgoing_edges_conflict_and_retry_preserves_fan_out_order() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    let mut value = json!({
        "id":"fan","entry":"root","strict":true,
        "nodes":[
            {"id":"a","kind":"task","config":"next","unhandled":["next"]},
            {"id":"b","kind":"task","config":"next","unhandled":["next"]},
            {"id":"root","kind":"task","config":"next","unhandled":["next"]}
        ],
        "edges":[
            {"from":"root","to":"b","route":"next"},
            {"from":"root","to":"a","route":"next"}
        ]
    });
    assert_eq!(
        failure(&value, &registry).path(),
        Some("nodes[2].unhandled[0]")
    );
    assert!(calls.lock().unwrap().is_empty());
    value["nodes"][2]["unhandled"] = json!([]);
    let runner = Runner::build(value, &registry)?;
    for number in [1, 2] {
        let output = pollster::block_on(runner.run(Message::new(number)))?;
        let order: Vec<_> = output.completions().iter().map(Completion::node).collect();
        assert_eq!(order, ["b", "a"]);
    }
    assert_eq!(calls.lock().unwrap().len(), 3);
    Ok(())
}
