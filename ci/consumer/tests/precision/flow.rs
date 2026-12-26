use flows::{Message, Registry, Runner, decision};
use serde_json::json;

use super::number;

#[test]
fn decisions_compare_and_return_the_original_digits() {
    let mut registry = Registry::new();
    decision::register(&mut registry).unwrap();
    for digits in ["1844674407370955161".to_owned(), "9".repeat(1_023)] {
        let expected = number(&format!("{digits}6"));
        let other = number(&format!("{digits}7"));
        let graph = json!({"id":"check","entry":"d","nodes":[{
            "id":"d","kind":"decision","config":{"rules":{
                "schemaVersion":"1.0","id":"orders",
                "payloads":[{"name":"target","value":expected}],
                "rules":[{"id":"select","when":[{"type":"item","as":"i",
                    "where":"i.key == target && i.key in [target]"}],"then":[]}]
            }}
        }]});
        let runner = Runner::build(graph.to_string(), &registry).unwrap();
        let facts = json!([
            {"type":"item","id":"skip","data":{"key":other}},
            {"type":"item","id":"keep","data":{"key":expected}}
        ]);
        let output = pollster::block_on(runner.run(Message::new(facts.clone()))).unwrap();
        let decision = output.completions()[0].message().payload();
        assert_eq!(decision["facts"], facts);
        let matched = decision["matched"].as_array().unwrap();
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0]["bindings"]["i"]["id"], "keep");
    }
}

#[test]
fn variable_bytes_include_every_integer_digit() {
    let mut registry = Registry::new();
    registry
        .bind("echo", [], |_, message| {
            Box::pin(async move { Ok(flows::Outcome::Complete(message)) })
        })
        .unwrap();
    let graph = r#"{"id":"large","entry":"echo","nodes":[{"id":"echo","kind":"echo"}]}"#;
    let mut limits = flows::Limits::default();
    limits.run.max_vars_bytes = r#"{"n":}"#.len() + 1024;
    let runner = Runner::build_with(graph, &registry, limits).unwrap();
    let input = |len| {
        let vars = flows::Vars::from(std::collections::BTreeMap::from([(
            "n".into(),
            number(&"9".repeat(len)),
        )]));
        (vars, Message::new(1))
    };
    pollster::block_on(runner.run(input(1024))).unwrap();
    let error = pollster::block_on(runner.run(input(1025))).unwrap_err();
    assert_eq!(error.code(), flows::error::Code::ResourceLimitExceeded);
    assert!(error.message().contains("variable bytes"));
}
