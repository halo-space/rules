//! Measure hot compilation separately from input cloning and cache warmup.
use std::hint::black_box;

use rules::{Cache, Compiler, json::Source};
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

fn sample<'a>(name: &str, bytes: usize, input: impl Fn() -> Source<'a>) {
    let compiler = Compiler::new();
    let cache = Cache::new(2).expect("valid capacity");
    let hit = |source| {
        compiler
            .compile_cached(black_box(source), &cache)
            .expect("valid definition")
    };
    let first = hit(input());
    let second = hit(input());
    assert!(std::ptr::eq(first.inspect().id, second.inspect().id));
    let run = || {
        let source = input();
        measure(|| drop(black_box(hit(source))))
    };
    for _ in 0..3 {
        run();
    }
    let count = if bytes < 1024 { 501 } else { 25 };
    let mut samples = (0..count).map(|_| run()).collect::<Vec<_>>();
    samples.sort_unstable();
    let median = samples[count / 2];
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.bytes(), bytes);
    #[cfg(feature = "alloc")]
    println!("{name}\t{bytes}\t{}\t{}", median.0, median.1);
    #[cfg(not(feature = "alloc"))]
    println!("{name}\t{bytes}\t{median}");
}

fn main() {
    let rows = (0..1024)
        .map(|i| {
            json!({
                "id":format!("r{i}"),"then":[],
                "when":[{"as":"x","type":"item","where":"x.qty > 1"}]
            })
        })
        .collect::<Vec<_>>();
    let doc = |data: Value| {
        json!({
            "id":"hot","metadata":{"data":data},"rules":[],"schemaVersion":"1.0"
        })
    };
    for (name, value) in [
        ("small", doc(json!(1))),
        ("string", doc(Value::String("x".repeat(1024 * 1024)))),
        ("escaped", doc(Value::String("a\n\"\\中".repeat(65536)))),
        ("numbers", doc(json!((0..32768).collect::<Vec<_>>()))),
        (
            "rules",
            json!({"id":"hot","rules":rows,"schemaVersion":"1.0"}),
        ),
        ("reordered", doc(json!([{"z":"y".repeat(256*1024),"a":1}]))),
    ] {
        let text = value.to_string();
        sample(&format!("{name}/value"), text.len(), || {
            value.clone().into()
        });
        sample(&format!("{name}/text"), text.len(), || text.as_str().into());
    }
}
