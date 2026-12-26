//! Measure joins with fixed visits and varying numbers of lazy variable reads.
use std::hint::black_box;

use rules::{Engine, Fact};
use serde_json::json;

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

const PREFIXES: usize = 4;
const CANDIDATES: usize = 256;

fn facts() -> Vec<Fact> {
    let users = (0..PREFIXES).map(|i| Fact::new("user", i.to_string(), json!({"min":0})));
    let orders =
        (0..CANDIDATES).map(|i| Fact::new("order", i.to_string(), json!({"qty":i, "read":i%2==0})));
    users.chain(orders).collect()
}

fn sample(count: usize, label: &str, condition: &str) {
    let vars = (0..count)
        .map(|i| json!({"name":format!("v{i}"),"expression":"o.qty"}))
        .collect::<Vec<_>>();
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"switch","rules":[{
            "id":"test","vars":vars,"when":[
                {"type":"user","as":"u"},
                {"type":"order","as":"o","where":condition}
            ],"then":[]
        }]
    }))
    .expect("valid join");
    let run = || {
        let input = facts();
        measure(|| {
            let output = engine.execute(black_box(input)).expect("join succeeds");
            assert_eq!(output.stats.visits, PREFIXES * (1 + CANDIDATES));
            assert_eq!(output.stats.hits, 0);
            drop(black_box(output));
        })
    };
    for _ in 0..3 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 21, _>(|_| run());
    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    #[cfg(feature = "alloc")]
    println!("{label}/{count}\t{}\t{}", median.0, median.1);
    #[cfg(not(feature = "alloc"))]
    println!("{label}/{count}\t{median}");
}

fn main() {
    sample(0, "plain", "o.qty < u.min");
    for count in [1, 32, 1024] {
        let last = format!("v{}", count - 1);
        sample(count, "skip", &format!("o.qty < u.min && {last} > 0"));
        sample(count, "one", &format!("{last} < u.min"));
        sample(count, "half", &format!("o.read && {last} < u.min"));
    }
    let mut terms = (0..31)
        .map(|i| format!("v{i} >= u.min"))
        .collect::<Vec<_>>();
    terms.push("v31 < u.min".to_owned());
    sample(32, "all", &terms.join(" && "));
}
