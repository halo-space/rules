//! Document processing. PDF parsing, embedding and storage remain host components.
use flows::{Context, Message, Outcome, Plan, Registry, Route, Runner, decision};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    for kind in ["parse", "chunk", "embed"] {
        registry.bind(kind, ["next"], |_, message| {
            Box::pin(async move {
                let (payload, mut metadata) = message.into_parts();
                let mut stages = metadata
                    .remove("stages")
                    .and_then(|value| value.as_array().cloned())
                    .unwrap_or_default();
                stages.push(json!("host component completed"));
                metadata.insert("stages".into(), stages.into());
                Ok(Outcome::Emit(vec![flows::Emit::new(
                    Route::new("next")?,
                    Message::with_metadata(payload, metadata),
                )]))
            })
        })?;
    }
    registry.bind("store", [], |_, message| {
        Box::pin(async move {
            let (payload, mut metadata) = message.into_parts();
            let mut stages = metadata
                .remove("stages")
                .and_then(|value| value.as_array().cloned())
                .unwrap_or_default();
            stages.push(json!("host component completed"));
            metadata.insert("stages".into(), stages.into());
            Ok(Outcome::Complete(Message::with_metadata(payload, metadata)))
        })
    })?;
    let plan = Plan::from_json(
        r#"{"id":"document","entry":"parse","nodes":[
      {"id":"parse","kind":"parse"},{"id":"chunk","kind":"chunk"},{"id":"embed","kind":"embed"},{"id":"store","kind":"store"}],
      "edges":[{"from":"parse","to":"chunk","route":"next"},{"from":"chunk","to":"embed","route":"next"},{"from":"embed","to":"store","route":"next"}]}"#,
        &registry,
    )?;
    let message = Message::with_metadata(
        json!({"object":"s3://docs/invoice.pdf"}),
        [
            ("tenant".into(), json!("shop")),
            ("request".into(), json!("req-1")),
        ]
        .into(),
    );
    let output = pollster::block_on(Runner::new(plan).run_with(Context::new(), message))?;
    println!(
        "{}",
        serde_json::to_string_pretty(output.completions()[0].message())?
    );
    Ok(())
}
