use std::collections::BTreeMap;

use flows::{Completion, Error, Message, Registry, Runner, decision, error::Code};
use pollster::block_on;
use rules::{Compiler, Limits};
use serde_json::{Value, json};

use super::{cause, facts};

const GRAPH: &str = include_str!("../../examples/orders/flow.json");

fn registry(limits: &Limits) -> Result<Registry, Box<dyn std::error::Error>> {
    let mut compiler = Compiler::with_limits(*limits);
    compiler.register("risky", 1, |args| {
        Ok(json!(args[0].as_i64().unwrap() >= 1000))
    })?;
    let mut registry = Registry::new();
    registry.register(decision::KIND, decision::Factory::new(compiler))?;
    Ok(registry)
}

#[test]
fn decisions_forward_updated_facts_and_preserve_routes_and_metadata()
-> Result<(), Box<dyn std::error::Error>> {
    let registry = registry(&Limits::default())?;
    let runner = Runner::build(GRAPH, &registry)?;
    let value: Value = serde_json::from_str(GRAPH)?;
    let value = Runner::build(value, &registry)?;
    let metadata = BTreeMap::from([
        ("trace".into(), json!({"tenant":"a","ids":[1,2]})),
        ("request".into(), json!("one")),
    ]);
    for (amount, selected) in [(200, "matched"), (2000, "unmatched"), (-1, "unmatched")] {
        let (payload, _) = facts(amount).into_parts();
        let input = Message::with_metadata(payload, metadata.clone());
        let output = block_on(runner.run(input.clone()))?;
        assert_eq!(output, block_on(value.run(input.clone()))?);
        let [
            Completion::Unhandled {
                node,
                route,
                message,
            },
        ] = output.completions()
        else {
            panic!("one terminal decision route expected");
        };
        assert_eq!(route.as_str(), selected);
        assert_eq!(message.metadata(), &metadata);
        if amount < 0 {
            assert_eq!(node, "validate");
            assert_eq!(message, &input);
            assert_eq!(output.stats().steps, 1);
            continue;
        }
        assert_eq!(node, "discount");
        assert_eq!(output.stats().steps, 3);
        let decision: rules::Decision = serde_json::from_value(message.payload().clone())?;
        assert_eq!(decision.id, "discount");
        assert_eq!(decision.facts[0].id, "order-1");
        assert_eq!(decision.facts[0].data["valid"], true);
        assert_eq!(decision.facts[0].data["risky"], amount >= 1000);
        assert_eq!(
            decision.facts[0]
                .data
                .get("discount")
                .and_then(serde_json::Value::as_i64),
            (amount < 1000).then_some(10)
        );
        assert_eq!(decision.updates.len(), usize::from(amount < 1000));
    }
    Ok(())
}

#[test]
fn output_is_explicit_and_validated_before_execution() -> Result<(), Error> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    let mut graph = json!({"id":"flow","entry":"step","nodes":[{
        "id":"step","kind":"decision","config":{"rules":{"schemaVersion":"1.0","id":"r","rules":[]}}
    }]});
    let run = |runner: Runner| block_on(runner.run(facts(5)));
    let expected = run(Runner::build(graph.clone(), &registry)?)?;
    graph["nodes"][0]["config"]["output"] = json!("decision");
    assert_eq!(run(Runner::build(graph.clone(), &registry)?)?, expected);
    for output in [
        json!(null),
        json!("events"),
        json!(true),
        json!(1),
        json!({"facts":true}),
        json!({"facts":null}),
        json!(["facts"]),
    ] {
        graph["nodes"][0]["config"]["output"] = output;
        let error = Runner::build(graph.clone(), &registry).unwrap_err();
        assert_eq!(
            (error.code(), error.node(), error.step()),
            (Code::InvalidConfiguration, Some("step"), None)
        );
        assert_eq!(
            error,
            Runner::build(graph.to_string(), &registry).unwrap_err()
        );
    }
    Ok(())
}

#[test]
fn projection_cannot_bypass_the_full_decision_limit() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 150;
    let registry = registry(&limits)?;
    let runner = Runner::build(GRAPH, &registry)?;
    let error = block_on(runner.run(facts(20))).unwrap_err();
    assert_eq!((error.node(), error.step()), (Some("validate"), Some(1)));
    assert_eq!(
        cause(&error).code(),
        rules::error::Code::ResourceLimitExceeded
    );
    assert_eq!(cause(&error).location().unwrap().path(), "decision bytes");
    Ok(())
}
