use flows::{
    Error, Limits, Registry, Runner, decision,
    error::{Code, Info},
};
use serde_json::{Value, json};

fn graph() -> Value {
    json!({
        "id":"load","entry":"a",
        "nodes":[{"id":"a","kind":"task"},{"id":"b","kind":"task"},
                 {"id":"c","kind":"task","join":["b","a"],"unhandled":["next"]}],
        "edges":[{"from":"a","to":"b","route":"next"},{"from":"a","to":"c","route":"next"},
                 {"from":"b","to":"c","route":"next"}]
    })
}

fn check(value: &Value, path: &str, code: Code) -> Error {
    let mut registry = Registry::new();
    registry
        .bind("task", ["next"], |_, _| unreachable!())
        .unwrap();
    decision::register(&mut registry).unwrap();
    let error = Runner::build(value.to_string(), &registry).unwrap_err();
    assert_eq!(
        error,
        Runner::build_with(value.clone(), &registry, Limits::default()).unwrap_err()
    );
    assert_eq!(error.code(), code, "{error}");
    assert_eq!(error.step(), None);
    assert_eq!(error.path(), Some(path), "{error}");
    let wire = serde_json::to_value(error.info()).unwrap();
    assert_eq!(wire["path"], path, "{error}");
    let info: Info = serde_json::from_value(wire).unwrap();
    assert_eq!(info, error.info());
    assert_eq!(info.path(), Some(path));
    error
}

#[test]
fn schema_fields_and_elements_keep_their_positions() {
    for (pointer, bad, path) in [
        ("/nodes/1/kind", json!(false), "nodes[1].kind"),
        ("/nodes/2/join/1", json!(42), "nodes[2].join[1]"),
        ("/nodes/2/unhandled/0", Value::Null, "nodes[2].unhandled[0]"),
        ("/edges/2/to", json!({}), "edges[2].to"),
        ("/edges/2", json!({"from":"b","to":"c"}), "edges[2].route"),
        ("/nodes/1", json!({"id":"b"}), "nodes[1].kind"),
    ] {
        let mut value = graph();
        *value.pointer_mut(pointer).unwrap() = bad;
        check(&value, path, Code::InvalidJson);
    }
    let mut value = graph();
    value["nodes"][2]["bad.key"] = json!(false);
    check(&value, r#"nodes[2]["bad.key"]"#, Code::InvalidJson);
    check(&Value::Null, "$", Code::InvalidJson);
}

#[test]
fn graph_errors_point_to_the_original_declarations() {
    for (pointer, bad, path, code) in [
        ("/entry", "unknown", "entry", Code::InvalidDefinition),
        ("/nodes/1/id", "a", "nodes[1].id", Code::DuplicateNode),
        (
            "/nodes/1/kind",
            "missing",
            "nodes[1].kind",
            Code::UnknownComponent,
        ),
        (
            "/edges/2/to",
            "other",
            "edges[2].to",
            Code::InvalidDefinition,
        ),
        (
            "/edges/2/route",
            "other",
            "edges[2].route",
            Code::UnsupportedRoute,
        ),
        (
            "/nodes/2/join/1",
            "b",
            "nodes[2].join[1]",
            Code::InvalidDefinition,
        ),
        (
            "/nodes/2/unhandled/0",
            "other",
            "nodes[2].unhandled[0]",
            Code::InvalidDefinition,
        ),
    ] {
        let mut value = graph();
        *value.pointer_mut(pointer).unwrap() = json!(bad);
        check(&value, path, code);
    }
    let mut value = graph();
    value["nodes"][1]["config"] = json!({"extra":true});
    check(&value, "nodes[1].config", Code::InvalidConfiguration);
}

#[test]
fn decision_paths_distinguish_the_graph_from_the_original_rule() {
    let mut value = graph();
    value["nodes"][1] = json!({"id":"b","kind":"decision","config":{"rules":{
        "id":"test","schemaVersion":"1.0","rules":[{
            "id":"r","rank":{},"when":[],"then":[]
        }]
    }}});
    let error = check(
        &value,
        "nodes[1].config.rules.rules[0].rank",
        Code::InvalidConfiguration,
    );
    assert_eq!(error.node(), Some("b"));
    assert_eq!(error.info().source().unwrap().path(), Some("rules[0].rank"));
    value["nodes"][1]["config"]["output"] = json!("other");
    check(&value, "nodes[1].config.output", Code::InvalidConfiguration);
    value["nodes"][1]["config"] = json!({});
    check(&value, "nodes[1].config.rules", Code::InvalidConfiguration);
}

#[test]
fn graph_paths_do_not_leak_into_execution() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("fail", [], |_, _| {
        Box::pin(async { Err(Error::new(Code::ComponentExecution, "failed")) })
    })?;
    let runner = Runner::build(
        json!({"id":"test","entry":"a","nodes":[{"id":"a","kind":"fail"}]}),
        &registry,
    )?;
    let error = pollster::block_on(runner.run(flows::Message::new(1))).unwrap_err();
    assert_eq!(error.path(), None);
    assert_eq!(error.info().path(), None);
    assert!(
        serde_json::to_value(error.info())
            .unwrap()
            .get("path")
            .is_none()
    );
    Ok(())
}

#[test]
fn malformed_text_and_limits_use_the_available_position() {
    let registry = Registry::new();
    for text in ["{", r#"{"id":"a","id":"b"}"#] {
        let error = Runner::build(text, &registry).unwrap_err();
        assert_eq!(error.path(), Some("$"));
        assert_eq!(error.info().path(), Some("$"));
    }
    let mut limits = Limits::default();
    limits.compile.max_edges = 2;
    let error = Runner::build_with(graph(), &registry, limits).unwrap_err();
    assert_eq!(
        error,
        Runner::build_with(graph().to_string(), &registry, limits).unwrap_err()
    );
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("edges[2]"));
    assert_eq!(error.info().path(), error.path());
}
