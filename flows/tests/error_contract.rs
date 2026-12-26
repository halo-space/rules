use flows::{Error, Message, Outcome, Registry, Runner, error::Code};

#[test]
fn direct_component_errors_have_no_fabricated_source() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("fail", [], |_, _| {
        Box::pin(async { Err(Error::new(Code::ComponentExecution, "host failure")) })
    })?;
    let graph = r#"{"id":"errors","entry":"fail","nodes":[{"id":"fail","kind":"fail"}]}"#;
    let runner = Runner::build(graph, &registry)?;
    let error = pollster::block_on(runner.run(Message::new(1))).expect_err("component fails");

    assert_eq!(error.code(), Code::ComponentExecution);
    assert_eq!(error.node(), Some("fail"));
    assert_eq!(error.step(), Some(1));
    assert!(std::error::Error::source(&error).is_none());
    Ok(())
}

#[test]
fn successful_component_errors_do_not_change_the_result_boundary() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("done", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let graph = r#"{"id":"done","entry":"done","nodes":[{"id":"done","kind":"done"}]}"#;
    let output = pollster::block_on(Runner::build(graph, &registry)?.run(Message::new(1)))?;

    assert_eq!(output.completions().len(), 1);
    assert_eq!(
        output.completions()[0].message().payload(),
        &serde_json::json!(1)
    );
    Ok(())
}
