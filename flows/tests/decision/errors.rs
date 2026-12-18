use flows::{Error, Message, Plan, Registry, Runner, decision};
use serde_json::json;

use super::plan;

pub(super) fn cause(error: &Error) -> &rules::Error {
    std::error::Error::source(error)
        .and_then(|source| source.downcast_ref::<rules::Error>())
        .expect("typed rule cause")
}

#[test]
fn decision_preserves_the_failing_condition() {
    let message = Message::new(json!([{"type":"order","id":"a","data":{"amount":true}}]));
    let error =
        pollster::block_on(Runner::new(plan()).run(message)).expect_err("invalid comparison");
    assert_eq!(error.code(), flows::error::Code::ComponentExecution);
    assert_eq!((error.node(), error.step()), (Some("check"), Some(1)));
    let source = cause(&error);
    assert_eq!(source.code(), &rules::error::Code::ExpressionEvaluation);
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
    assert_eq!(error.code(), flows::error::Code::InvalidConfiguration);
    assert_eq!((error.node(), error.step()), (Some("check"), None));
    let source = cause(&error);
    assert_eq!(source.code(), &rules::error::Code::UnknownPatternReference);
    assert_eq!(source.rule_id(), Some("invalid"));
    assert_eq!(
        source.location().unwrap().phase(),
        rules::error::Phase::Compile
    );
    assert_eq!(source.path(), Some("rules[0].when[0].where"));
}

#[test]
fn malformed_config_and_messages_have_no_rule_cause() -> Result<(), Error> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    let rules = json!({"schemaVersion":"1.0","id":"r","rules":[]});
    for config in [
        json!([rules]),
        json!({}),
        json!({"rules":rules,"extra":true}),
    ] {
        let graph = json!({"id":"flow","entry":"check","nodes":[
            {"id":"check","kind":"decision","config":config}
        ]});
        let error = Plan::from_value(graph, &registry).expect_err("bad configuration");
        assert_eq!(error.code(), flows::error::Code::InvalidConfiguration);
        assert_eq!((error.node(), error.step()), (Some("check"), None));
        assert!(std::error::Error::source(&error).is_none());
    }
    let error = pollster::block_on(Runner::new(plan()).run(Message::new(json!({}))))
        .expect_err("not a fact array");
    assert_eq!(error.code(), flows::error::Code::InvalidMessage);
    assert_eq!((error.node(), error.step()), (Some("check"), Some(1)));
    assert!(std::error::Error::source(&error).is_none());
    Ok(())
}
