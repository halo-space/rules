#[path = "error_info/wire.rs"]
mod wire;

use flows::{Error, Message, Registry, Runner, error::Code};
use serde_json::json;

#[test]
fn flow_error_info_round_trips_component_context() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("fail", [], |_, _| {
        Box::pin(async { Err(Error::new(Code::ComponentExecution, "host failure")) })
    })?;
    let graph = r#"{"id":"errors","entry":"fail","nodes":[{"id":"fail","kind":"fail"}]}"#;
    let error = pollster::block_on(Runner::build(graph, &registry)?.run(Message::new(1)))
        .expect_err("component fails");

    let info = error.info();
    let value = serde_json::to_value(&info).expect("info should serialize");
    assert_eq!(value["code"], "component_execution");
    assert_eq!(value["message"], "node 'fail': host failure");
    assert_eq!(value["node"], "fail");
    assert_eq!(value["step"], 1);
    assert!(value["source"].is_null());
    assert!(value["join"].is_null());

    let decoded: flows::error::Info = serde_json::from_value(value).expect("info should decode");
    assert_eq!(decoded, info);
    assert_eq!(
        serde_json::to_value(decoded).expect("decoded info"),
        json!({
            "code": "component_execution",
            "message": "node 'fail': host failure",
            "node": "fail",
            "step": 1,
            "source": null,
            "join": null
        })
    );
    Ok(())
}
