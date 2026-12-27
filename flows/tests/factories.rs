use std::sync::{Arc, Mutex};

use flows::{
    Component, Emit, Error, Limits, Message, Outcome, Registry, Route, Runner,
    error::Code,
    flow::{BoxFuture, Node},
};
use serde_json::{Value, json};

#[path = "factories/exits.rs"]
mod exits;

struct Forward(Route);

impl Component for Forward {
    fn routes(&self) -> &[Route] {
        std::slice::from_ref(&self.0)
    }

    fn execute<'a>(&'a self, _: &'a Node<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move { Ok(Outcome::Emit(vec![Emit::new(self.0.clone(), message)])) })
    }
}

type Calls = Arc<Mutex<Vec<(&'static str, Value)>>>;

fn register(registry: &mut Registry, kind: &'static str, calls: &Calls) -> Result<(), Error> {
    let calls = calls.clone();
    registry.register(kind, move |config: &Value| {
        calls.lock().unwrap().push((kind, config.clone()));
        let label = config
            .as_str()
            .ok_or_else(|| Error::new(Code::InvalidConfiguration, "expected route"))?;
        Ok(Forward(Route::new(label)?))
    })
}

fn graph() -> Value {
    json!({
        "id":"chain", "entry":"start", "strict":true,
        "nodes":[
            {"id":"middle","kind":"task","config":"save"},
            {"id":"end","kind":"sink","config":"done","unhandled":["done"]},
            {"id":"start","kind":"task","config":"parse"}
        ],
        "edges":[
            {"from":"start","route":"parse","to":"middle"},
            {"from":"middle","route":"save","to":"end"}
        ]
    })
}

#[test]
fn first_missing_kind_precedes_configuration_and_route_checks() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    let mut value = graph();
    value["nodes"][2]["kind"] = json!("missing");
    for config in [json!("save"), Value::Null, json!("other")] {
        value["nodes"][0]["config"] = config;
        let error = Runner::build(value.to_string(), &registry).unwrap_err();
        assert_eq!(
            (error.code(), error.node(), error.step()),
            (Code::UnknownComponent, Some("end"), None)
        );
        assert!(error.message().contains("sink"));
        assert_eq!(
            Runner::build_with(value.clone(), &registry, Limits::default()).unwrap_err(),
            error
        );
        assert_eq!(calls.lock().unwrap().len(), 0);
    }
    Ok(())
}

#[test]
fn graph_checks_precede_registration() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    let mut limits = Limits::default();
    limits.compile.max_nodes = 2;
    let error = Runner::build_with(graph(), &registry, limits).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);

    let mut value = graph();
    value["nodes"][1]["join"] = json!(["middle"]);
    let error = Runner::build(value, &registry).unwrap_err();
    assert_eq!(error.code(), Code::InvalidDefinition);
    assert_eq!(error.node(), Some("end"));
    assert_eq!(calls.lock().unwrap().len(), 0);
    Ok(())
}

#[test]
fn retry_builds_each_node_once_in_declaration_order() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    let error = Runner::build(graph(), &registry).unwrap_err();
    assert_eq!(error.code(), Code::UnknownComponent);
    assert_eq!(calls.lock().unwrap().len(), 0);

    register(&mut registry, "sink", &calls)?;
    let runner = Runner::build(graph(), &registry)?;
    drop(registry);
    for input in [1, 2] {
        let output = pollster::block_on(runner.run(Message::new(input)))?;
        assert_eq!(output.stats().steps, 3);
        assert_eq!(output.completions()[0].node(), "end");
    }
    assert_eq!(
        *calls.lock().unwrap(),
        [
            ("task", json!("save")),
            ("sink", json!("done")),
            ("task", json!("parse"))
        ]
    );
    Ok(())
}

#[test]
fn construction_stops_at_the_first_bad_node() -> Result<(), Error> {
    for (config, code) in [
        (Value::Null, Code::InvalidConfiguration),
        (json!("other"), Code::UnsupportedRoute),
    ] {
        let calls = Calls::default();
        let mut registry = Registry::new();
        register(&mut registry, "sink", &calls)?;
        register(&mut registry, "task", &calls)?;
        let mut value = graph();
        value["nodes"][0]["config"] = config;
        let error = Runner::build(value, &registry).unwrap_err();
        assert_eq!(
            (error.code(), error.node(), error.step()),
            (code, Some("middle"), None)
        );
        assert_eq!(calls.lock().unwrap().len(), 1);
    }
    Ok(())
}

#[test]
fn positional_nodes_and_edges_fail_before_any_factory() -> Result<(), Error> {
    let calls = Calls::default();
    let mut registry = Registry::new();
    register(&mut registry, "task", &calls)?;
    register(&mut registry, "sink", &calls)?;
    for (pointer, bad, path) in [
        ("/nodes/2", json!(["start", "task", "parse"]), "nodes[2]"),
        ("/edges/1", json!(["middle", "end", "save"]), "edges[1]"),
    ] {
        let mut value = graph();
        *value.pointer_mut(pointer).unwrap() = bad;
        let error = Runner::build(value.to_string(), &registry).unwrap_err();
        assert_eq!(error.code(), Code::InvalidJson);
        assert_eq!(error.path(), Some(path));
        assert_eq!(
            Runner::build_with(value, &registry, Limits::default()).unwrap_err(),
            error
        );
        assert!(calls.lock().unwrap().is_empty());
    }
    Ok(())
}

#[test]
fn the_factory_owns_the_shape_of_its_config() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.register("task", |config: &Value| {
        assert_eq!(config, &json!([["a","task"],{"nodes":[["b","task"]]}]));
        Ok(Forward(Route::new("done")?))
    })?;
    Runner::build(
        json!({"id":"load","entry":"a","strict":true,"nodes":[{
            "id":"a","kind":"task","unhandled":["done"],
            "config":[["a","task"],{"nodes":[["b","task"]]}]
        }]}),
        &registry,
    )?;
    Ok(())
}

#[test]
fn factory_receives_literal_config_keys_in_both_forms() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.register("task", |config: &Value| {
        assert_eq!(config["$serde_json::private::Number"], "21");
        Ok(Forward(Route::new("done")?))
    })?;
    let graph = json!({"id":"demo","entry":"a","nodes":[
        {"id":"a","kind":"task","config":{"$serde_json::private::Number":"21"}}
    ]});
    Runner::build(graph.to_string(), &registry)?;
    Runner::build(graph, &registry)?;
    Ok(())
}
