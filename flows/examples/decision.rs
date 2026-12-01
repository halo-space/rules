use std::error::Error as StdError;
use std::sync::Arc;

use flows::{
    BoxFuture, Component, Error, ErrorCode, ExecutionContext, Factory, Message, Outcome, Plan,
    Registry, Route, Runner, decision,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    label: String,
}

struct Build;

struct Report {
    label: String,
}

impl Factory for Build {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let config: Config = serde_json::from_value(config.clone())
            .map_err(|error| Error::new(ErrorCode::InvalidConfiguration, error.to_string()))?;
        Ok(Arc::new(Report {
            label: config.label,
        }))
    }
}

impl Component for Report {
    fn routes(&self) -> &[Route] {
        &[]
    }

    fn execute<'a>(
        &'a self,
        _context: &'a ExecutionContext<'a>,
        message: Message,
    ) -> BoxFuture<'a> {
        Box::pin(async move {
            println!("{}", self.label);
            println!(
                "{}",
                serde_json::to_string_pretty(message.payload()).map_err(|error| {
                    Error::new(ErrorCode::ComponentExecution, error.to_string())
                })?
            );
            Ok(Outcome::Complete(message))
        })
    }
}

fn main() -> Result<(), Box<dyn StdError>> {
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    registry.register("report", Build)?;

    let plan = Plan::from_json(
        r#"{
            "id":"order_review",
            "entry":"evaluate",
            "nodes":[
                {
                    "id":"evaluate",
                    "kind":"decision",
                    "config":{"rules":{
                        "schemaVersion":"1.0",
                        "id":"orders",
                        "rules":[{
                            "id":"large_order",
                            "when":[{"type":"order","as":"order","where":"order.amount >= 10000"}],
                            "then":[]
                        }]
                    }}
                },
                {"id":"review","kind":"report","config":{"label":"manual review"}},
                {"id":"approve","kind":"report","config":{"label":"automatic approval"}}
            ],
            "edges":[
                {"from":"evaluate","to":"review","route":"matched"},
                {"from":"evaluate","to":"approve","route":"unmatched"}
            ]
        }"#,
        &registry,
    )?;
    let facts = Message::new(json!([{
        "type":"order",
        "id":"order-1",
        "data":{"amount":12000}
    }]));
    let output = pollster::block_on(Runner::new(plan).run(facts))?;

    assert_eq!(output.completions()[0].node(), "review");
    Ok(())
}
