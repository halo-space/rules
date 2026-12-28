#[path = "api/condition.rs"]
mod condition;
#[path = "api/controls.rs"]
mod controls;
#[path = "api/envelope.rs"]
mod envelope;
#[path = "api/exits.rs"]
mod exits;
#[path = "api/fields.rs"]
mod fields;
#[path = "api/hits.rs"]
mod hits;
#[path = "api/input.rs"]
mod input;
#[path = "api/inspect.rs"]
mod inspect;
#[path = "api/target.rs"]
mod target;

use flows::{Message, Registry, Runner, decision, run::Options};
use rules::{Engine, Fact};
use serde_json::{Value, json};

fn order() -> Fact {
    Fact::new("order", "a", json!({"qty":0}))
}

fn compile(rules: &Value) -> Result<Runner, flows::Error> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    Runner::build(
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
    let engine = Engine::build(valid.clone()).expect("valid program");
    let runner = compile(&valid).expect("valid flow");
    let failure =
        pollster::block_on(runner.explain(Message::new(json!([order()])), Options::new()))
            .expect_err("division by zero");
    assert_eq!(failure.steps.len(), 1);
    for (error, original, code, step) in [
        (
            compile(&bad).expect_err("unknown root"),
            Engine::build(bad).expect_err("invalid rules"),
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
        let rule_code: rules::error::Code = cause.code();
        let flow_code: flows::error::Code = error.code();
        let snapshot = error.info();
        let path = step
            .is_none()
            .then_some("nodes[0].config.rules.rules[0].then[1].args.lines[0].price");
        assert_eq!(error.path(), path);
        assert_eq!(snapshot.path(), path);
        assert_eq!(flow_code, snapshot.code());
        assert_eq!(
            rule_code,
            snapshot.source().expect("nested rule error").code()
        );
        assert_eq!(rule_code, original.info().code());
        assert_eq!(rule_code, original.code());
        assert_eq!(cause, &original);
        assert_eq!(cause.path(), Some("rules[0].then[1].args.lines[0].price"));
    }
}

#[test]
fn rule_and_flow_clients_see_the_same_wire_fields() -> Result<(), Box<dyn std::error::Error>> {
    let rules = definition("{{o.qty}}");
    let decision = Engine::build(rules.clone())?.execute(order())?;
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
    let output = pollster::block_on(compile(&rules)?.run(Message::new(json!([order()]))))?;
    assert_eq!(output.completions()[0].message().payload(), &value);
    assert_eq!(serde_json::from_value::<rules::Decision>(value)?, decision);
    Ok(())
}

#[test]
fn error_info_envelopes_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    let bad = definition("{{unknown.price}}");
    let rule_error = Engine::build(bad.clone()).expect_err("unknown pattern should fail");
    let rule_wire = serde_json::to_value(rule_error.info())?;
    assert_eq!(rule_wire["code"], "unknown_expression_reference");
    assert_eq!(rule_wire["path"], "rules[0].then[1].args.lines[0].price");
    assert_eq!(rule_wire["location"]["phase"], "compile");
    assert_eq!(
        serde_json::from_value::<rules::error::Info>(rule_wire)?,
        rule_error.info()
    );

    let flow_error = compile(&bad).expect_err("decision configuration should fail");
    let flow_wire = serde_json::to_value(flow_error.info())?;
    assert_eq!(flow_wire["code"], "invalid_configuration");
    assert_eq!(flow_wire["node"], "check");
    assert_eq!(
        flow_wire["path"],
        "nodes[0].config.rules.rules[0].then[1].args.lines[0].price"
    );
    assert_eq!(
        flow_wire["source"]["path"],
        "rules[0].then[1].args.lines[0].price"
    );
    assert_eq!(flow_wire["source"]["code"], "unknown_expression_reference");
    assert_eq!(
        serde_json::from_value::<flows::error::Info>(flow_wire)?,
        flow_error.info()
    );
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

    let engine = Engine::build(definition("{{o.qty}}"))?;
    engine.check(Order)?;
    engine.check_batch([Order]).collect::<Result<(), _>>()?;
    let expected = engine.execute(order())?;
    assert_eq!(engine.execute(vec![order()])?, expected);
    assert_eq!(engine.execute(Order)?, expected);
    let decisions = engine.batch([Order]).collect::<Result<Vec<_>, _>>()?;
    assert_eq!(decisions, [expected]);
    Ok(())
}

#[test]
fn custom_inputs_supply_a_path_while_the_engine_owns_the_phase() -> Result<(), rules::Error> {
    struct Invalid;
    impl rules::fact::Input for Invalid {
        fn into_facts(self) -> Result<Vec<Fact>, rules::Error> {
            Err(
                rules::Error::new(rules::error::Code::InvalidFact, "missing id")
                    .with_path("orders[2].id"),
            )
        }
    }

    let engine = Engine::build(definition("{{o.qty}}"))?;
    let error = engine.check(Invalid).expect_err("invalid order");
    assert_eq!(
        engine.check_batch([Invalid]).next(),
        Some(Err(error.clone()))
    );
    assert_eq!(error, engine.execute(Invalid).expect_err("invalid order"));
    assert_eq!(error.path(), Some("orders[2].id"));
    assert_eq!(error.rule_id(), None);
    let snapshot = error.info();
    let location = snapshot.location().expect("input location");
    assert_eq!(location.phase(), rules::error::Phase::Fact);
    assert_eq!(location.path(), "orders[2].id");
    Ok(())
}

#[test]
fn invalid_definitions_keep_the_same_path_across_boundaries()
-> Result<(), Box<dyn std::error::Error>> {
    let mut rules = definition("{{o.qty}}");
    rules["rules"][0]["rank"] = json!({});
    let error = Engine::build(rules.to_string()).unwrap_err();
    assert_eq!(error, Engine::build(rules).unwrap_err());
    assert_eq!(error.path(), Some("rules[0].rank"));
    let snapshot: rules::error::Info =
        serde_json::from_str(&serde_json::to_string(&error.info())?)?;
    assert_eq!(snapshot.path(), error.path());
    assert_eq!(snapshot.location().unwrap().path(), "rules[0].rank");

    let graph = json!({"id":"x","entry":"a","nodes":[
        {"id":"a","kind":"task"},{"id":"b","kind":"task","join":["a",null]}
    ]});
    let registry = Registry::new();
    let error = Runner::build(graph.to_string(), &registry).unwrap_err();
    assert_eq!(error, Runner::build(graph, &registry).unwrap_err());
    assert_eq!(error.path(), Some("nodes[1].join[1]"));
    let snapshot: flows::error::Info =
        serde_json::from_str(&serde_json::to_string(&error.info())?)?;
    assert_eq!(snapshot.path(), error.path());
    assert_eq!(snapshot, error.info());
    Ok(())
}
