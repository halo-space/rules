//! Compare prefix width, expansion and selected output costs independently.
use std::hint::black_box;

use rules::{Engine, Fact, Policy};
use serde_json::json;

#[path = "bindings/total.rs"]
mod total;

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

fn sample(label: &str, width: usize, count: usize) {
    let mut patterns = (0..width)
        .map(|i| json!({"type":"root","as":format!("a{i}")}))
        .collect::<Vec<_>>();
    let mut item = json!({"type":"item","as":"i"});
    if label == "alpha" {
        item["where"] = json!("i.key == 1");
    }
    patterns.push(item);
    let mut facts = vec![Fact::new("root", "r", json!({"key":1}))];
    facts.extend((0..count).map(|i| Fact::new("item", i.to_string(), json!({"key":1}))));
    if label == "lookup" {
        patterns.push(json!({"type":"check","as":"c","where":"c.key == a0.key"}));
        facts.push(Fact::new("check", "c", json!({"key":1})));
    }
    let policy = if label == "all" {
        Policy::All
    } else {
        Policy::First
    };
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"width","policy":policy,"rules":[
            {"id":"match","when":patterns,"then":[]}
        ]
    }))
    .expect("valid benchmark");
    let run = || {
        let input = facts.clone();
        measure(|| {
            let decision = engine.execute(black_box(input)).expect("valid expansion");
            assert_eq!(decision.stats.hits, count);
            assert_eq!(
                decision.matched.len(),
                if label == "all" { count } else { 1 }
            );
            assert_eq!(decision.matched[0].bindings["i"].id, "0");
            drop(black_box(decision));
        })
    };
    for _ in 0..2 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 9, _>(|_| run());
    samples.sort_unstable();
    println!("{label}/{width}/{count}\t{:?}", samples[4]);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("total") {
        total::run();
        return;
    }
    for width in [0, 1, 8, 64] {
        sample("first", width, 1024);
    }
    for count in [1, 64, 4096] {
        sample("first", 64, count);
    }
    for label in ["alpha", "lookup", "all"] {
        sample(label, 64, 1024);
    }
}
