use std::error::Error as StdError;
use std::sync::Arc;

use flows::{
    BoxFuture, Component, Error, ErrorCode, Factory, Message, Outcome, Plan, Registry, Route,
    Runner, decision, flow::Context,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    label: String,
}

struct Build;

struct Sink {
    label: String,
}

impl Factory for Build {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let config: Config = serde_json::from_value(config.clone()).map_err(|error| {
            Error::new(
                ErrorCode::InvalidConfiguration,
                format!("invalid event sink configuration: {error}"),
            )
        })?;
        Ok(Arc::new(Sink {
            label: config.label,
        }))
    }
}

impl Component for Sink {
    fn routes(&self) -> &[Route] {
        &[]
    }

    fn execute<'a>(&'a self, _context: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            let (payload, mut metadata) = message.into_parts();
            metadata.insert("handled".to_owned(), json!(self.label));
            Ok(Outcome::Complete(Message::with_metadata(payload, metadata)))
        })
    }
}

fn main() -> Result<(), Box<dyn StdError>> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.register("event_sink", Build)?;

    let plan = Plan::from_json(
        r#"
        {
          "id":"event_routing",
          "entry":"evaluate",
          "nodes":[
            {
              "id":"evaluate",
              "kind":"decision",
              "config":{"rules":{
                "schemaVersion":"1.0",
                "id":"event_rules",
                "rules":[{
                  "id":"large_order",
                  "when":[{"type":"order","as":"order","where":"order.amount >= 10000"}],
                  "then":[]
                }]
              }}
            },
            {"id":"notify","kind":"event_sink","config":{"label":"notify"}},
            {"id":"archive","kind":"event_sink","config":{"label":"archive"}}
          ],
          "edges":[
            {"from":"evaluate","to":"notify","route":"matched"},
            {"from":"evaluate","to":"archive","route":"unmatched"}
          ]
        }
        "#,
        &registry,
    )?;

    let message = Message::with_metadata(
        json!([{"type":"order","id":"order-1","data":{"amount":12000}}]),
        [("request".to_owned(), json!("req-1"))]
            .into_iter()
            .collect(),
    );
    let runner = Runner::new(plan);
    let matched = pollster::block_on(runner.run(message))?;
    assert_eq!(matched.completions()[0].node(), "notify");

    let unmatched = pollster::block_on(
        runner.run(Message::with_metadata(
            json!([{"type":"order","id":"order-2","data":{"amount":100}}]),
            [("request".to_owned(), json!("req-2"))]
                .into_iter()
                .collect(),
        )),
    )?;
    assert_eq!(unmatched.completions()[0].node(), "archive");

    println!("{}", serde_json::to_string_pretty(&matched.completions())?);
    println!(
        "{}",
        serde_json::to_string_pretty(&unmatched.completions())?
    );
    Ok(())
}
