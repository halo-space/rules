use std::collections::BTreeMap;

use flows::{
    Context, Message, Outcome, Plan, Registry, Runner,
    error::Code,
    run::{Cancellation, Options},
};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    registry.bind("report", [], |ctx, message| {
        Box::pin(async move {
            ctx.check()?;
            let (payload, metadata) = message.into_parts();
            Ok(Outcome::Complete(Message::with_metadata(
                json!({"tenant": ctx.get("tenant"), "payload": payload}),
                metadata,
            )))
        })
    })?;
    let plan = Plan::from_json(
        r#"{
          "id": "control_demo",
          "entry": "report",
          "nodes": [{"id": "report", "kind": "report"}],
          "edges": []
        }"#,
        &registry,
    )?;
    let runner = Runner::new(plan);

    let context =
        Context::from_variables(BTreeMap::from([("tenant".to_owned(), json!("tenant-a"))]));
    let output =
        pollster::block_on(runner.run_with(context, Message::new(json!({"request": "r-1"}))))?;
    let completion = output
        .completions()
        .first()
        .ok_or("expected one completion")?;
    assert_eq!(completion.message().payload()["tenant"], json!("tenant-a"));

    let cancellation = Cancellation::new();
    cancellation.cancel();
    let error = pollster::block_on(runner.run_with_options(
        Context::new(),
        Message::new(json!({})),
        Options::new().with_cancellation(cancellation),
    ))
    .expect_err("cancelled runs must stop before dispatch");
    assert_eq!(error.code(), Code::Cancelled);
    assert_eq!(error.node(), Some("report"));
    assert_eq!(error.step(), Some(1));

    println!("normal output: {:?}", output.completions());
    println!("cancelled run: {error}");
    Ok(())
}
