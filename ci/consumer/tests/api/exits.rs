use flows::{
    Registry, Runner,
    error::{Code, Info},
};
use serde_json::json;

#[test]
fn invalid_exits_precede_missing_registrations_and_keep_their_source() {
    let registry = Registry::new();
    let text = r#"{"id":"f","entry":"a","nodes":[
        {"id":"a","kind":"missing"},
        {"id":"b","kind":"missing","unhandled":["next","n\u0065xt"]}
    ],"edges":[{"from":"a","to":"b","route":"next"}]}"#;
    let error = Runner::build(text, &registry).unwrap_err();
    let value: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(Runner::build(value, &registry).unwrap_err(), error);
    let wire = serde_json::to_string(&error.info()).unwrap();
    let info: Info = serde_json::from_str(&wire).unwrap();
    assert_eq!(info.code(), Code::InvalidDefinition);
    assert_eq!(info.path(), Some("nodes[1].unhandled[1]"));
    assert_eq!(info.node(), Some("b"));
    assert_eq!(info.step(), None);
    assert!(info.message().contains("duplicate"));
}

#[test]
fn component_route_errors_follow_declarations_in_each_phase() {
    for (declared, exits, path, name) in [
        (vec!["z", "z"], json!(["bad"]), "nodes[0].config", "z"),
        (
            vec!["z", "a", "b"],
            json!(["b", "other", "absent"]),
            "nodes[0].unhandled[1]",
            "other",
        ),
        (vec!["z", "a", "b"], json!(["b"]), "nodes[0].unhandled", "z"),
    ] {
        let mut registry = Registry::new();
        registry
            .bind("task", declared, |_, _| unreachable!())
            .unwrap();
        let graph = json!({"id":"f","entry":"n","strict":true,
            "nodes":[{"id":"n","kind":"task","unhandled":exits}]});
        let error = Runner::build(graph, &registry).unwrap_err();
        assert_eq!(error.node(), Some("n"));
        assert_eq!(error.path(), Some(path));
        assert!(error.message().contains(&format!("'{name}'")), "{error}");
    }
}
