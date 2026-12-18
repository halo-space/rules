mod chain;
mod errors;
mod host;
mod routes;

use errors::cause;

use std::sync::Arc;

use flows::{
    BoxFuture, Component, Error, Factory, Message, Outcome, Plan, Registry, Route, Runner,
    decision, flow::Context,
};
use serde_json::{Value, json};

struct Complete;

struct Sink;

impl Factory for Complete {
    fn build(&self, _config: &Value) -> Result<Arc<dyn Component>, Error> {
        Ok(Arc::new(Sink))
    }
}

impl Component for Sink {
    fn routes(&self) -> &[Route] {
        &[]
    }

    fn execute<'a>(&'a self, _context: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    }
}

fn plan() -> Plan {
    let mut registry = Registry::new();
    decision::register(&mut registry).expect("decision registration should succeed");
    registry
        .register("sink", Complete)
        .expect("sink registration should succeed");
    Plan::from_json(
        r#"{
            "id":"route_order",
            "entry":"check",
            "nodes":[
                {
                    "id":"check",
                    "kind":"decision",
                    "config":{"rules":{
                        "schemaVersion":"1.0",
                        "id":"orders",
                        "rules":[{
                            "id":"large_order",
                            "when":[{"type":"order","as":"order","where":"order.amount >= 100"}],
                            "then":[]
                        }]
                    }}
                },
                {"id":"accepted","kind":"sink"},
                {"id":"ignored","kind":"sink"}
            ],
            "edges":[
                {"from":"check","to":"accepted","route":"matched"},
                {"from":"check","to":"ignored","route":"unmatched"}
            ]
        }"#,
        &registry,
    )
    .expect("decision graph should compile")
}

fn facts(amount: i64) -> Message {
    Message::new(json!([{
        "type":"order",
        "id":"order-1",
        "data":{"amount":amount}
    }]))
}

#[test]
fn decision_routes_matched_output() {
    let output = pollster::block_on(Runner::new(plan()).run(facts(150)))
        .expect("matched decision should run");

    assert_eq!(output.completions()[0].node(), "accepted");
    assert_eq!(
        output.completions()[0].message().payload()["matched"][0]["ruleId"],
        "large_order"
    );
}

#[test]
fn decision_routes_unmatched_output() {
    let output = pollster::block_on(Runner::new(plan()).run(facts(20)))
        .expect("unmatched decision should run");

    assert_eq!(output.completions()[0].node(), "ignored");
    assert_eq!(
        output.completions()[0].message().payload()["matched"],
        json!([])
    );
}

#[test]
fn invalid_decision_input_reports_the_node() {
    let error = pollster::block_on(Runner::new(plan()).run(Message::new(json!({"bad":true}))))
        .expect_err("invalid Fact payload should fail");

    assert!(error.message().contains("node 'check'"));
    assert!(error.message().contains("Fact array"));
}
