use std::error::Error as StdError;

use flows::{
    Component, Emit, Error, Message, Outcome, Registry, Route, Runner,
    error::Code,
    flow::{BoxFuture, Node},
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StageConfig {
    label: String,
    #[serde(default)]
    complete: bool,
}

struct Stage {
    label: String,
    complete: bool,
    next: Route,
}

impl Stage {
    fn new(config: &Value) -> Result<Self, Error> {
        let config: StageConfig = serde_json::from_value(config.clone()).map_err(|error| {
            Error::new(
                Code::InvalidConfiguration,
                format!("invalid stage configuration: {error}"),
            )
        })?;
        Ok(Self {
            label: config.label,
            complete: config.complete,
            next: Route::new("next")?,
        })
    }
}

impl Component for Stage {
    fn routes(&self) -> &[Route] {
        std::slice::from_ref(&self.next)
    }

    fn execute<'a>(&'a self, context: &'a Node<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            context.check()?;
            let (payload, mut metadata) = message.into_parts();
            let mut stages = metadata
                .remove("stages")
                .and_then(|value| value.as_array().cloned())
                .unwrap_or_default();
            stages.push(json!({"node": context.id(), "label": self.label}));
            metadata.insert("stages".to_owned(), Value::Array(stages));
            let message = Message::with_metadata(payload, metadata);

            if self.complete {
                Ok(Outcome::Complete(message))
            } else {
                Ok(Outcome::Emit(vec![Emit::new(self.next.clone(), message)]))
            }
        })
    }
}

fn main() -> Result<(), Box<dyn StdError>> {
    let mut registry = Registry::new();
    registry.register("stage", Stage::new)?;
    let runner = Runner::build(
        r#"
        {
          "id": "generic_pipeline",
          "entry": "parse",
          "nodes": [
            {"id": "parse", "kind": "stage", "config": {"label": "parse"}},
            {"id": "chunk", "kind": "stage", "config": {"label": "chunk"}},
            {"id": "store", "kind": "stage", "config": {"label": "store", "complete": true}}
          ],
          "edges": [
            {"from": "parse", "to": "chunk", "route": "next"},
            {"from": "chunk", "to": "store", "route": "next"}
          ]
        }
        "#,
        &registry,
    )?;

    let output = pollster::block_on(runner.run(Message::new(json!({
        "documentId": "doc-1"
    }))))?;
    let message = output.completions()[0].message();
    assert_eq!(message.metadata()["stages"][2]["label"], json!("store"));
    println!("{}", serde_json::to_string_pretty(message.metadata())?);

    Ok(())
}
