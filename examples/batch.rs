use rules::{Engine, Error, Fact};
use serde_json::json;

fn main() -> Result<(), Error> {
    let engine = Engine::from_json(
        r#"{
        "schemaVersion":"1.0","id":"orders",
        "rules":[{
            "id":"review",
            "when":[{"type":"order","as":"o","where":"o.amount >= 10000"}],
            "then":[]
        }]
    }"#,
    )?;

    let orders = [("a", 12000), ("b", 450), ("c", 16000)];
    let facts = orders.map(|(id, amount)| Fact::new("order", id, json!({"amount":amount})));
    for ((id, _), result) in orders.into_iter().zip(engine.batch(facts)) {
        match result {
            Ok(decision) => println!("order {id}, review = {}", decision.stats.selected_hits > 0),
            Err(error) => eprintln!("order {id} failed, {error}"),
        }
    }
    Ok(())
}
