use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use flows::{
    Component, Error, Factory, Registry, Runner, decision,
    error::Code,
    inspect::{self, Check},
};
use serde_json::{Value, json};

struct Probe(Arc<AtomicUsize>);

impl Factory for Probe {
    fn build(&self, _: &Value) -> Result<Arc<dyn Component>, Error> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Err(Error::new(Code::InvalidConfiguration, "build only"))
    }
}

#[test]
fn a_factory_named_decision_is_opaque_and_cannot_mask_build_order() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = Registry::new();
    registry.register("decision", Probe(calls.clone()))?;
    registry.bind("end", [], |_, _| panic!())?;
    let mut input = json!({
        "id":"check", "entry":"a", "strict":true,
        "nodes":[
            {"id":"a","kind":"decision","config":{"password":"secret"},"unhandled":["skip"]},
            {"id":"b","kind":"end"}
        ],
        "edges":[{"from":"a","route":"unverified","to":"b"}]
    });
    let preview = inspect::graph(input.clone(), &registry)?;
    assert_eq!(preview.nodes[0].check, Check::Deferred);
    assert!(!format!("{preview:?}").contains("secret"));
    assert_eq!(
        serde_json::to_value(preview).unwrap()["nodes"][0],
        json!({
            "id":"a", "kind":"decision", "unhandled":["skip"], "join":[], "status":"deferred"
        })
    );
    input["nodes"][1]["config"] = json!(true);
    let error = inspect::graph(input.clone(), &registry).unwrap_err();
    assert_eq!(error.path(), Some("nodes[1].config"));
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let error = Runner::build(input, &registry).unwrap_err();
    assert_eq!(error.path(), Some("nodes[0].config"));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    Ok(())
}

#[test]
fn inspection_never_prepares_embedded_rules_or_runs_host_functions()
-> Result<(), Box<dyn std::error::Error>> {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let mut compiler = rules::Compiler::new();
    compiler.register("threshold", 0, move |_| {
        seen.fetch_add(1, Ordering::Relaxed);
        Ok(json!(100))
    })?;
    let mut registry = Registry::new();
    registry.register("approval", decision::Factory::new(compiler))?;
    let input = json!({
        "id":"orders", "entry":"check", "strict":true,
        "nodes":[{"id":"check","kind":"approval","config":{"rules":{
            "id":"orders","schemaVersion":"1.0",
            "payloads":[{"name":"min","expression":"threshold()"}],
            "rules":[{"id":"review","when":[{"type":"order","as":"o","where":"o.amount >= min"}],"then":[]}]
        }}}]
    });
    let preview = inspect::graph(input.to_string(), &registry)?;
    assert_eq!(preview.nodes[0].check, Check::Deferred);
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let error = Runner::build(input, &registry).unwrap_err();
    assert_eq!(error.path(), Some("nodes[0].unhandled"));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    Ok(())
}
