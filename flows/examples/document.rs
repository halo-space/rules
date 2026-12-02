use std::error::Error as StdError;
use std::sync::Arc;

use flows::{
    BoxFuture, Component, Emit, Error, ErrorCode, Factory, Message, Outcome, Plan, Registry, Route,
    Runner, flow::Context,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    label: String,
    #[serde(default)]
    complete: bool,
}

struct Build;

struct Stage {
    label: String,
    complete: bool,
    next: Route,
}

impl Factory for Build {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let config: Config = serde_json::from_value(config.clone()).map_err(|error| {
            Error::new(
                ErrorCode::InvalidConfiguration,
                format!("invalid document stage configuration: {error}"),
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

    fn execute<'a>(&'a self, _context: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            let (payload, mut metadata) = message.into_parts();
            let mut stages = metadata
                .remove("stages")
                .and_then(|value| value.as_array().cloned())
                .unwrap_or_default();
            stages.push(json!({"stage": self.label}));
            let message = Message::with_metadata(
                payload,
                [
                    ("stages".to_owned(), Value::Array(stages)),
                    ("document".to_owned(), json!("doc-1")),
                ]
                .into_iter()
                .collect(),
            );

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
    registry.register("document_stage", Build)?;
    let plan = Plan::from_json(
        r#"
        {
          "id": "document_to_vector",
          "entry": "parse",
          "nodes": [
            {"id":"parse","kind":"document_stage","config":{"label":"parse_pdf"}},
            {"id":"chunk","kind":"document_stage","config":{"label":"chunk"}},
            {"id":"embed","kind":"document_stage","config":{"label":"embed"}},
            {"id":"store","kind":"document_stage","config":{"label":"store_vector","complete":true}}
          ],
          "edges": [
            {"from":"parse","to":"chunk","route":"next"},
            {"from":"chunk","to":"embed","route":"next"},
            {"from":"embed","to":"store","route":"next"}
          ]
        }
        "#,
        &registry,
    )?;

    let output = pollster::block_on(
        Runner::new(plan).run(Message::new(json!({"object":"s3://docs/doc-1.pdf"}))),
    )?;
    let completion = output.completions().first().expect("one completion");
    assert_eq!(output.stats().steps, 4);
    assert_eq!(output.stats().emits, 3);
    assert_eq!(output.stats().completions, 1);
    assert_eq!(completion.node(), "store");
    println!(
        "{}",
        serde_json::to_string_pretty(completion.message().metadata())?
    );
    Ok(())
}
