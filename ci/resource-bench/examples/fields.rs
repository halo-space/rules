//! Independent lazy reads of one field, with alias and short-circuit controls.
use std::hint::black_box;

use rules::{Engine, Fact};
use serde_json::{Value, json};

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

#[cfg(feature = "alloc")]
fn measure(run: impl FnOnce()) -> (u64, usize) {
    meter::reset();
    run();
    let alloc = meter::snapshot();
    (alloc.calls, alloc.peak_bytes)
}

#[cfg(not(feature = "alloc"))]
fn measure(run: impl FnOnce()) -> u128 {
    let start = std::time::Instant::now();
    run();
    start.elapsed().as_nanos()
}

fn sample(label: &str, count: usize, data: &Value, source: &str) {
    let mut vars = Vec::new();
    if label == "nested" {
        vars.push(json!({"name":"root","expression":"o.data"}));
    }
    let mut terms = Vec::new();
    for i in 0..count {
        let expression = if label == "alias" && i > 0 {
            "v0"
        } else {
            source
        };
        vars.push(json!({"name":format!("v{i}"), "expression":expression}));
        terms.push(format!("exists(v{i})"));
    }
    let mut condition = terms.join(" && ");
    if label == "skip" {
        condition = format!("true || ({condition})");
    }
    let mut graph = json!({"schemaVersion":"1.0","id":"fields","rules":[{
        "id":"check","vars":vars,
        "when":[{"type":"order","as":"o","where":condition}],"then":[]
    }]});
    let input = if label == "payload" {
        graph["payloads"] = json!([{"name":"settings","value":data}]);
        json!({})
    } else {
        data.clone()
    };
    let engine = Engine::build(graph).expect("valid paths");
    let run = || {
        let fact = Fact::new("order", "o", input.clone());
        measure(|| {
            let decision = engine.execute(black_box(fact)).expect("field read");
            assert_eq!(decision.stats.hits, 1);
            drop(black_box(decision));
        })
    };
    for _ in 0..3 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 15, _>(|_| run());
    samples.sort_unstable();
    println!("{label}/{count}\t{:?}", samples[7]);
}

fn main() {
    let text = json!({"text":"x".repeat(65_536)});
    let list = json!({"items":vec!["x".repeat(64);1024]});
    for count in [1, 48] {
        sample("field", count, &text, "o.text");
        sample("alias", count, &text, "o.text");
        sample("nested", count, &text, "root.text");
        sample("payload", count, &text, "settings.text");
        sample("list", count, &list, "o.items");
        sample("scalar", count, &json!({"n":42}), "o.n");
        sample("skip", count, &text, "o.text");
    }
}
