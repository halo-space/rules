use flows::{
    Registry, Runner, decision,
    error::Code,
    inspect::{self, Check, Graph},
    limits::Compile,
};
use serde_json::json;

#[test]
fn a_preview_retains_wiring_and_marks_unbuilt_dependencies() -> Result<(), flows::Error> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.bind("review", ["approved", "skip"], |_, _| {
        panic!("unexpected execution")
    })?;
    let text = r#"{"id":"orders","entry":"a","nodes":[
        {"id":"a","kind":"review","unhandled":["skip"]},
        {"id":"b","kind":"decision","config":{"rules":"pending"}}
    ],"edges":[{"from":"a","route":"approved","to":"b"}]}"#;
    let basic = inspect::graph(text, None)?;
    assert!(
        basic
            .nodes
            .iter()
            .all(|node| node.check == Check::Unchecked)
    );

    let preview: Graph<'_> = inspect::graph_with(text, &registry, Compile::default())?;
    let Check::Checked { routes, ref exits } = preview.nodes[0].check else {
        panic!("expected fixed routes");
    };
    assert_eq!(routes[0].as_str(), "approved");
    assert_eq!(exits[0].as_str(), "skip");
    assert_eq!(preview.nodes[1].check, Check::Deferred);
    let wire = serde_json::to_value(preview).unwrap();
    assert_eq!(
        wire["nodes"][1],
        json!({
            "id":"b","kind":"decision","join":[],"unhandled":[],"status":"deferred"
        })
    );
    assert_eq!(wire["edges"][0]["to"], "b");
    assert!(Runner::build(text, &registry).is_err());

    let invalid = text.replace("approved", "approve");
    let error = inspect::graph(&invalid, &registry).unwrap_err();
    assert_eq!(error.code(), Code::UnsupportedRoute);
    assert_eq!(error.path(), Some("edges[0].route"));
    assert_eq!(
        error.info(),
        Runner::build(invalid, &registry).unwrap_err().info()
    );
    Ok(())
}
