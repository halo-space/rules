//! Order risk and discounting. Persistence and command dispatch stay in the host.
use rules::{Engine, Error, Fact};
use serde_json::json;

const RULES: &str = r#"{
  "schemaVersion":"1.0", "id":"order_policy", "policy":"first",
  "rules":[
    {"id":"risk","rank":10,"when":[{"type":"order","as":"o","where":"o.amount >= 10000"}],
     "then":[{"type":"assign","target":"o.risk","value":"'review'"},
             {"type":"invoke","name":"orders.review","args":{"orderId":"{{o.id}}"}}]},
    {"id":"discount","when":[{"type":"order","as":"o","where":"o.amount >= 1000"}],
     "then":[{"type":"assign","target":"o.discount","value":"10"}]}
  ]
}"#;

fn main() -> Result<(), Error> {
    let engine = Engine::from_json(RULES)?;
    for (id, amount) in [("order-1", 12_000), ("order-2", 2_000), ("order-3", 80)] {
        let decision = engine.execute(Fact::new("order", id, json!({"amount": amount})))?;
        println!(
            "{id}: {}",
            serde_json::to_string(&decision)
                .map_err(|error| Error::new(rules::error::Code::InvalidJson, error.to_string()))?
        );
    }
    Ok(())
}
