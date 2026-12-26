use flows::{Emit, Message, Outcome, Registry, Route, Runner, decision, error::Code, run::Options};
use pollster::block_on;
use serde_json::{Value, json};

use super::{compile, order};

#[test]
fn downstream_errors_point_into_the_current_payload() -> Result<(), Box<dyn std::error::Error>> {
    let graph = json!({"id":"pipeline","entry":"wrap","nodes":[
        {"id":"wrap","kind":"pair"},
        {"id":"check","kind":"decision","config":{"rules":{
            "schemaVersion":"1.0","id":"orders","rules":[]
        }}}
    ],"edges":[{"from":"wrap","route":"next","to":"check"}]});
    let mut registry = Registry::new();
    registry.bind("pair", ["next"], |_, message| {
        Box::pin(async move {
            let pair = Message::new(json!([order(), message.payload()]));
            Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, pair)]))
        })
    })?;
    decision::register(&mut registry)?;
    let runner = Runner::build(graph.to_string(), &registry)?;
    for (record, path) in [
        (json!(["order", "b", {}]), "payload[1]"),
        (json!({"type":"order","data":{}}), "payload[1].id"),
        (json!({"type":false,"id":"b","data":{}}), "payload[1].type"),
        (
            json!({"type":"order","id":"b","data":{},"x.y":1}),
            r#"payload[1]["x.y"]"#,
        ),
    ] {
        let failure = block_on(runner.explain(Message::new(record), Options::new())).unwrap_err();
        assert_eq!(failure.steps.len(), 2);
        let error = failure.error;
        assert_eq!(error.code(), Code::InvalidMessage);
        assert_eq!(error.path(), Some(path));
        let wire = serde_json::to_vec(&error.info())?;
        let value: Value = serde_json::from_slice(&wire)?;
        assert_eq!(value["path"], path);
        assert_eq!(value["code"], "invalid_message");
        let info: flows::error::Info = serde_json::from_slice(&wire)?;
        assert_eq!(info, error.info());
        assert_eq!((info.node(), info.step()), (Some("check"), Some(2)));
        assert_eq!(info.path(), Some(path));
        assert!(info.source().is_none());
    }
    Ok(())
}

#[test]
fn duplicate_identity_retains_the_original_rule_diagnostic()
-> Result<(), Box<dyn std::error::Error>> {
    let rules = json!({"schemaVersion":"1.0","id":"orders","rules":[]});
    let runner = compile(&rules)?;
    let error = block_on(runner.run(Message::new(json!([order(), order()])))).unwrap_err();
    let original = rules::Engine::build(rules)?
        .execute(vec![order(), order()])
        .unwrap_err();
    let snapshot: flows::error::Info = serde_json::from_slice(&serde_json::to_vec(&error.info())?)?;
    assert_eq!(snapshot.code(), Code::ComponentExecution);
    assert_eq!(snapshot.path(), Some("payload[1].id"));
    assert_eq!(snapshot.source(), Some(&original.info()));
    assert_eq!(original.path(), Some("facts[1].id"));
    assert_eq!(
        original.location().unwrap().phase(),
        rules::error::Phase::Fact
    );
    Ok(())
}
