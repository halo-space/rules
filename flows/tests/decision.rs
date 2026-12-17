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

fn cause(error: &Error) -> &rules::Error {
    std::error::Error::source(error)
        .and_then(|source| source.downcast_ref::<rules::Error>())
        .expect("typed rule cause")
}

#[test]
fn decision_preserves_the_failing_condition() {
    let message = Message::new(json!([{"type":"order","id":"a","data":{"amount":true}}]));
    let error =
        pollster::block_on(Runner::new(plan()).run(message)).expect_err("invalid comparison");
    assert_eq!(error.code(), flows::ErrorCode::ComponentExecution);
    assert_eq!((error.node(), error.step()), (Some("check"), Some(1)));
    let source = cause(&error);
    assert_eq!(source.code(), &rules::ErrorCode::ExpressionEvaluation);
    assert_eq!(source.rule_id(), Some("large_order"));
    let location = source.location().unwrap();
    assert_eq!(location.phase(), rules::error::Phase::Match);
    assert_eq!(location.path(), "rules[0].when[0].where");
}

#[test]
fn decision_preserves_the_compile_error() {
    let mut registry = Registry::new();
    decision::register(&mut registry).expect("valid registration");
    let input = json!({"id":"verify","entry":"check","nodes":[{
        "id":"check","kind":"decision","config":{"rules":{
            "schemaVersion":"1.0","id":"orders","rules":[{
                "id":"invalid","when":[{"type":"order","as":"o","where":"other.qty > 0"}],"then":[]
            }]
        }}
    }]});
    let error = Plan::from_json(input.to_string(), &registry).expect_err("invalid reference");
    assert_eq!(error.code(), flows::ErrorCode::InvalidConfiguration);
    assert_eq!((error.node(), error.step()), (Some("check"), None));
    let source = cause(&error);
    assert_eq!(source.code(), &rules::ErrorCode::UnknownPatternReference);
    assert_eq!(source.rule_id(), Some("invalid"));
    assert_eq!(
        source.location().unwrap().phase(),
        rules::error::Phase::Compile
    );
    assert_eq!(source.path(), Some("rules[0].when[0].where"));
}

fn routes(strict: bool, unhandled: &Value, edges: &Value) -> Result<Plan, Error> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.register("sink", Complete)?;
    let graph = json!({
        "id":"route","strict":strict,"entry":"check","nodes":[
            {"id":"check","kind":"decision","unhandled":unhandled,"config":{"rules":{
                "schemaVersion":"1.0","id":"orders","rules":[{"id":"check_order",
                "when":[{"type":"order","as":"o","where":"o.amount > 0"}],"then":[]}]
            }}},
            {"id":"a","kind":"sink"},{"id":"b","kind":"sink"}
        ],"edges":edges
    });
    Plan::from_json(graph.to_string(), &registry)
}

#[test]
fn strict_exits_distinguish_missing_routes_from_unhandled_and_complete() {
    let edges = json!([{"from":"check","route":"matched","to":"a"},{"from":"check","route":"matched","to":"b"}]);
    let error = routes(true, &json!([]), &edges).expect_err("unmatched has no exit");
    assert_eq!(error.code(), flows::ErrorCode::InvalidDefinition);
    assert_eq!(error.node(), Some("check"));
    assert!(error.message().contains("unmatched"));
    for (strict, exits) in [(true, json!(["unmatched"])), (false, json!([]))] {
        let runner = Runner::new(routes(strict, &exits, &edges).expect("valid exits"));
        let output = pollster::block_on(runner.run(facts(0))).expect("unhandled");
        assert!(
            matches!(output.completions(),[flows::Completion::Unhandled{route,..}] if route.as_str()=="unmatched")
        );
        let output = pollster::block_on(runner.run(facts(1))).expect("connected");
        assert!(matches!(
            output.completions(),
            [
                flows::Completion::Complete { .. },
                flows::Completion::Complete { .. }
            ]
        ));
    }
}

#[test]
fn explicit_exits_must_be_declared_unique_and_unconnected() {
    for strict in [false, true] {
        for exits in [
            json!(["unknown"]),
            json!(["unmatched", "unmatched"]),
            json!(["matched"]),
            json!([" "]),
        ] {
            let edges = json!([{"from":"check","route":"matched","to":"a"},{"from":"check","route":"matched","to":"b"}]);
            let error = routes(strict, &exits, &edges).expect_err("invalid exits");
            assert_eq!(error.node(), Some("check"));
        }
    }
}

#[test]
fn route_index_preserves_interleaved_target_order() {
    let edges = json!([
        {"from":"check","route":"matched","to":"b"},
        {"from":"check","route":"unmatched","to":"a"},
        {"from":"check","route":"matched","to":"a"}
    ]);
    let runner = Runner::new(routes(true, &json!([]), &edges).expect("valid strict graph"));
    for (amount, expected) in [(1, vec!["b", "a"]), (0, vec!["a"]), (1, vec!["b", "a"])] {
        let output = pollster::block_on(runner.run(facts(amount))).expect("valid run");
        let actual: Vec<_> = output
            .completions()
            .iter()
            .map(flows::Completion::node)
            .collect();
        assert_eq!(actual, expected);
    }
}
