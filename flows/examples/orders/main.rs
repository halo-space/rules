use std::collections::BTreeMap;

use flows::{Message, Registry, Runner, Vars, decision, run::Options};
use futures_util::StreamExt;
use rules::{Compiler, Limits, Observer, Stats};
use serde_json::json;

struct Audit {
    tenant: String,
    node: String,
}

impl Observer for Audit {
    fn on_complete(&mut self, stats: &Stats) {
        println!("{} {} hits={}", self.tenant, self.node, stats.hits);
    }
}

fn order(tenant: &str, id: &str, amount: i64) -> (Vars, Message) {
    let context = Vars::from(BTreeMap::from([("tenant".into(), json!(tenant))]));
    let facts = json!([{"type":"order","id":id,"data":{"amount":amount}}]);
    let metadata = BTreeMap::from([("request".into(), json!(id))]);
    (context, Message::with_metadata(facts, metadata))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    limits.run.max_facts = 1;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("risky", 1, |args| {
        let amount = args[0].as_i64().ok_or("expected an integer amount")?;
        Ok(json!(amount >= 1000))
    })?;
    let factory = decision::Factory::new(compiler).with_observer(|ctx| Audit {
        tenant: ctx
            .vars()
            .get("tenant")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("guest")
            .to_owned(),
        node: ctx.id().to_owned(),
    });
    let mut registry = Registry::new();
    registry.register(decision::KIND, factory)?;
    let runner = Runner::build(include_str!("flow.json"), &registry)?;
    let orders = [
        order("a", "one", 200),
        order("b", "two", 2000),
        order("a", "three", -1),
    ];
    let options = Options::new().with_concurrency(2.try_into()?);
    let results = pollster::block_on(runner.batch(orders, options)?.collect::<Vec<_>>());
    for result in results {
        let output = result?;
        let end = &output.completions()[0];
        let message = end.message();
        println!(
            "{} {} {}",
            message.metadata()["request"],
            end.node(),
            message.payload()
        );
    }
    Ok(())
}
