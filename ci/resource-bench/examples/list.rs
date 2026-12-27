//! Measure complete list calls and array comparisons on prebuilt inputs.
use std::hint::black_box;

use rules::{Engine, Fact};
use serde_json::{Value, json};

#[path = "list/arrays.rs"]
mod arrays;
#[path = "list/literal.rs"]
mod literal;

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

fn sample(name: &str, data: &Value, condition: &str, hits: usize) {
    let engine = Engine::build(json!({
        "schemaVersion":"1.0", "id":"list",
        "rules":[{"id":"check", "when":[{"type":"order","as":"o","where":condition}], "then":[]}]
    }))
    .expect("valid list condition");
    let run = || {
        let input = Fact::new("order", "a", data.clone());
        measure(|| {
            let result = engine.execute(black_box(input)).expect("valid input");
            assert_eq!(result.stats.hits, hits);
            drop(black_box(result));
        })
    };
    for _ in 0..5 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 31, _>(|_| run());
    samples.sort_unstable();
    println!("{name}\t{:?}", samples[15]);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("arrays") {
        arrays::run();
        return;
    }
    for n in [4, 16_384] {
        let data = json!({"x":(1..=n).collect::<Vec<_>>()});
        for (name, condition, hits) in [
            ("in", "1 in o.x".to_owned(), 1),
            ("first", "list.contains(o.x, 1)".to_owned(), 1),
            ("last", format!("list.contains(o.x, {n})"), 1),
            ("miss", "list.contains(o.x, 0)".to_owned(), 0),
            ("length", format!("list.length(o.x) == {n}"), 1),
            (
                "twice",
                format!("list.length(o.x) == {n} && list.contains(o.x, 1)"),
                1,
            ),
            ("skip", "true || list.contains(o.x, 1)".to_owned(), 1),
        ] {
            sample(&format!("{name}/{n}"), &data, &condition, hits);
        }
    }
    let text = json!({"x":vec!["x".repeat(64);1024]});
    sample("text", &text, "list.length(o.x) == 1024", 1);
    sample("needle", &text, "list.contains([], o.x)", 0);
    literal::run();
}
