use flows::{Context, Message, Plan, Registry, Runner, decision, run::Options};
use rules::{Engine, Fact};
use serde_json::{Value, json};

fn order() -> Fact {
    Fact::new("order", "a", json!({"qty":0}))
}

fn plan(rules: &Value) -> Result<Plan, flows::Error> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    Plan::from_value(
        json!({"id":"flow","entry":"check","nodes":[
            {"id":"check","kind":"decision","config":{"rules":rules}}
        ]}),
        &registry,
    )
}

fn definition(expr: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"price","when":[{"type":"order","as":"o"}],
        "then":[{"type":"assign","target":"o.status","value":"'ok'"},
                {"type":"invoke","name":"save","args":{"lines":[{"price":expr}]}}]
    }]})
}

#[test]
fn both_decision_stages_preserve_the_original_rule_error() {
    let bad = definition("{{unknown.price}}");
    let valid = definition("{{1 / o.qty}}");
    let engine = Engine::from_value(valid.clone()).expect("valid program");
    let runner = Runner::new(plan(&valid).expect("valid flow"));
    let failure = pollster::block_on(runner.explain(
        Context::new(),
        Message::new(json!([order()])),
        Options::new(),
    ))
    .expect_err("division by zero");
    assert_eq!(failure.steps.len(), 1);
    for (error, original, code, step) in [
        (
            plan(&bad).expect_err("unknown root"),
            Engine::from_value(bad).expect_err("invalid rules"),
            flows::error::Code::InvalidConfiguration,
            None,
        ),
        (
            failure.error,
            engine.execute(order()).expect_err("invalid quantity"),
            flows::error::Code::ComponentExecution,
            Some(1),
        ),
    ] {
        assert_eq!(
            (error.code(), error.node(), error.step()),
            (code, Some("check"), step)
        );
        let cause = std::error::Error::source(&error)
            .and_then(|source| source.downcast_ref::<rules::Error>())
            .expect("typed cause");
        let rule_code: &rules::error::Code = cause.code();
        assert_eq!(rule_code, original.code());
        assert_eq!(cause, &original);
        assert_eq!(cause.path(), Some("rules[0].then[1].args.lines[0].price"));
    }
}

#[test]
fn rule_and_flow_clients_see_the_same_wire_fields() -> Result<(), Box<dyn std::error::Error>> {
    let rules = definition("{{o.qty}}");
    let decision = Engine::from_value(rules.clone())?.execute(order())?;
    let update: &rules::Update = &decision.updates[0];
    let command: &rules::Command = &decision.commands[0];
    assert_eq!(update.path, "o.status");
    assert_eq!(command.name, "save");
    assert_eq!(decision.stats.selected, 1);
    let value = serde_json::to_value(&decision)?;
    assert_eq!(value["commands"][0]["name"], "save");
    assert_eq!(value["stats"]["commands"], 1);
    assert_eq!(value["stats"]["selected"], 1);
    assert!(value.get("invocations").is_none());
    assert!(value["stats"].get("selectedHits").is_none());
    let output =
        pollster::block_on(Runner::new(plan(&rules)?).run(Message::new(json!([order()]))))?;
    assert_eq!(output.completions()[0].message().payload(), &value);
    assert_eq!(serde_json::from_value::<rules::Decision>(value)?, decision);
    Ok(())
}

#[test]
fn custom_input_matches_builtin_inputs() -> Result<(), rules::Error> {
    struct Order;

    impl rules::fact::Input for Order {
        fn into_facts(self) -> Result<Vec<Fact>, rules::Error> {
            Ok(vec![order()])
        }
    }

    let engine = Engine::from_value(definition("{{o.qty}}"))?;
    let expected = engine.execute(order())?;
    assert_eq!(engine.execute(vec![order()])?, expected);
    assert_eq!(engine.execute(Order)?, expected);
    let decisions = engine.batch([Order]).collect::<Result<Vec<_>, _>>()?;
    assert_eq!(decisions, [expected]);
    Ok(())
}
