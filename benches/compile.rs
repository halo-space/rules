use std::time::Instant;

use rules::{Engine, Fact};
use serde_json::json;

fn main() {
    let rules = (0..300)
        .map(|i| {
            json!({
                "id": format!("r{i}"),
                "when":[{"type":"order","as":"o","where":"o.amount > 1000"}],
                "then":[]
            })
        })
        .collect::<Vec<_>>();
    for count in [0, 100, 500, 1000] {
        let payloads = (0..count)
            .map(|i| json!({"name":format!("p{i}"),"value":1}))
            .collect::<Vec<_>>();
        let source = json!({"schemaVersion":"1.0","id":"bench","payloads":payloads,"rules":rules})
            .to_string();
        let mut samples = [0; 7];
        for time in &mut samples {
            let start = Instant::now();
            let engine = Engine::from_json(&source).expect("valid definition");
            *time = start.elapsed().as_micros();
            let fact = Fact::new("order", "1", json!({"amount":33}));
            assert_eq!(engine.execute(fact).expect("valid order").stats.hits, 0);
        }
        samples.sort_unstable();
        println!(
            "payloads={count} rules=300 bytes={} median={}us",
            source.len(),
            samples[3]
        );
    }
}
