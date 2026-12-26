//! Complete joins with controlled bucket occupancy and unused variables.
use std::hint::black_box;

use rules::{Engine, Fact, Mode};
use serde_json::json;

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

const PREFIXES: usize = 1024;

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

fn sample(label: &str, count: usize, mode: Mode, condition: &str, visits: usize, hits: usize) {
    let wide = label.starts_with("wide");
    let mut patterns = Vec::new();
    let mut facts = Vec::new();
    if wide {
        facts.push(Fact::new("root", "r", json!({})));
        patterns.extend((0..64).map(|i| json!({"type":"root","as":format!("p{i}")})));
    }
    let visits = visits + patterns.len() + PREFIXES;
    patterns.push(json!({"type":"user","as":"u"}));
    patterns.push(json!({"type":"order","as":"o","mode":mode,"where":condition}));
    let vars = (0..count)
        .map(|i| json!({"name":format!("v{i}"),"expression":"u.id"}))
        .collect::<Vec<_>>();
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"miss","policy":"first",
        "rules":[{"id":"check","vars":vars,"when":patterns,"then":[]}]
    }))
    .expect("valid join");
    facts.extend((0..PREFIXES).map(|i| Fact::new("user", i.to_string(), json!({}))));
    if label != "empty" {
        facts.push(Fact::new(
            "order",
            "0",
            json!({"owner":"none","tag":null,"user":"user","root":"r"}),
        ));
    }

    let run = || {
        let input = facts.clone();
        measure(|| {
            let result = engine.execute(black_box(input)).expect("join succeeds");
            assert_eq!(result.stats.visits, visits, "{label}");
            assert_eq!(result.stats.hits, hits, "{label}");
            drop(black_box(result));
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
    let miss = "o.owner == u.id";
    for count in [0, 128] {
        sample("miss", count, Mode::One, miss, 1, 0);
        sample("wide", count, Mode::One, "o.owner == p0.id", 1, 0);
    }
    sample("empty", 128, Mode::One, miss, 0, 0);
    sample("sparse", 128, Mode::One, "o.id == u.id", 2, 1);
    sample(
        "scan",
        128,
        Mode::One,
        "o.type != u.type",
        PREFIXES,
        PREFIXES,
    );
    sample(
        "full",
        128,
        Mode::One,
        "o.user == u.type",
        1 + PREFIXES,
        PREFIXES,
    );
    sample(
        "fallback",
        128,
        Mode::One,
        "o.owner == u.id && o.tag == u.tag",
        1 + PREFIXES,
        0,
    );
    sample("exists", 128, Mode::Exists, miss, PREFIXES, 0);
    sample("not", 128, Mode::Not, miss, PREFIXES, PREFIXES);
    sample(
        "wide-pair",
        128,
        Mode::One,
        "o.owner == p0.id && o.id == u.id",
        1,
        0,
    );
    sample(
        "wide-hit",
        128,
        Mode::One,
        "o.root == p0.id",
        1 + PREFIXES,
        PREFIXES,
    );
}
