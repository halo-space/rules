use std::error::Error as StdError;
use std::sync::Arc;

use flows::{
    BoxFuture, Component, Error, ErrorCode, ExecutionContext, Factory, Message, Outcome, Plan,
    Registry, Route, Runner,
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

struct StageFactory;

struct Stage {
    label: String,
    complete: bool,
    next: Route,
}

impl Factory for StageFactory {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let config: StageConfig = serde_json::from_value(config.clone()).map_err(|error| {
            Error::new(
                ErrorCode::InvalidConfiguration,
                format!("invalid stage configuration: {error}"),
            )
        })?;
        Ok(Arc::new(Stage {
            label: config.label,
            complete: config.complete,
            next: Route::new("next")?,
        }))
    }
}

impl Component for Stage {
    fn routes(&self) -> &[Route] {
        std::slice::from_ref(&self.next)
    }

    fn execute<'a>(&'a self, context: &'a ExecutionContext<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            context.check()?;
            let (payload, mut metadata) = message.into_parts();
            let mut stages = metadata
                .remove("stages")
                .and_then(|value| value.as_array().cloned())
                .unwrap_or_default();
            stages.push(json!({"node": context.node_id(), "label": self.label}));
            metadata.insert("stages".to_owned(), Value::Array(stages));
            let message = Message::with_metadata(payload, metadata);

            if self.complete {
                Ok(Outcome::Complete(message))
            } else {
                Ok(Outcome::Emit(vec![flows::Emission::new(
                    self.next.clone(),
                    message,
                )]))
            }
        })
    }
}

fn main() -> Result<(), Box<dyn StdError>> {
    let mut registry = Registry::new();
    registry.register("stage", StageFactory)?;
    let plan = Plan::from_json(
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

    let output = pollster::block_on(Runner::new(plan).run(Message::new(json!({
        "documentId": "doc-1"
    }))))?;
    let message = output.completions()[0].message();
    assert_eq!(message.metadata()["stages"][2]["label"], json!("store"));
    println!("{}", serde_json::to_string_pretty(message.metadata())?);

    Ok(())
}
