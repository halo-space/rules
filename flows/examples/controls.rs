use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::sync::Arc;

use flows::{
    BoxFuture, Component, Context, Error, ErrorCode, Factory, Message, Outcome, Plan, Registry,
    Route, Runner,
    flow::Context as FlowContext,
    run::{Cancellation, Options},
};
use serde_json::{Value, json};

struct ContextReporter;

impl Factory for ContextReporter {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        if !config.is_object() {
            return Err(Error::new(
                ErrorCode::InvalidConfiguration,
                "reporter config must be an object",
            ));
        }
        Ok(Arc::new(ContextReporter))
    }
}

impl Component for ContextReporter {
    fn routes(&self) -> &[Route] {
        &[]
    }

    fn execute<'a>(&'a self, context: &'a FlowContext<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            context.check()?;
            let tenant = context.get("tenant").cloned().unwrap_or(Value::Null);
            let (payload, metadata) = message.into_parts();
            Ok(Outcome::Complete(Message::with_metadata(
                json!({"tenant": tenant, "payload": payload}),
                metadata,
            )))
        })
    }
}

fn main() -> Result<(), Box<dyn StdError>> {
    let mut registry = Registry::new();
    registry.register("context_reporter", ContextReporter)?;
    let plan = Plan::from_json(
        r#"{
          "id": "control_demo",
          "entry": "report",
          "nodes": [{"id": "report", "kind": "context_reporter", "config": {}}],
          "edges": []
        }"#,
        &registry,
    )?;
    let runner = Runner::new(plan);

    let context =
        Context::from_variables(BTreeMap::from([("tenant".to_owned(), json!("tenant-a"))]));
    let output =
        pollster::block_on(runner.run_with(context, Message::new(json!({"request": "r-1"}))))?;
    let completion = output.completions().first().expect("one completion");
    assert_eq!(completion.message().payload()["tenant"], json!("tenant-a"));

    let cancellation = Cancellation::new();
    cancellation.cancel();
    let error = pollster::block_on(runner.run_with_options(
        Context::new(),
        Message::new(json!({})),
        Options::new().with_cancellation(cancellation),
    ))
    .expect_err("cancelled runs must stop before dispatch");
    assert_eq!(error.code(), ErrorCode::Cancelled);
    assert_eq!(error.node(), Some("report"));
    assert_eq!(error.step(), Some(1));

    println!("normal output: {:?}", output.completions());
    println!("cancelled run: {error}");
    Ok(())
}
