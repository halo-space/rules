//! Compare selected records and repeated commands across binding widths.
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

fn sample(label: &str, width: usize, count: usize, invoke: &Value) {
    // The widths are powers of two. An odd multiplier permutes the names.
    let when = (0..width)
        .map(|i| json!({"type":"item","as":format!("x{}", i * 37 % width)}))
        .collect::<Vec<_>>();
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"commands","rules":[{
            "id":"record","when":when,"then":vec![invoke; count]
        }]
    }))
    .expect("valid bindings");
    let run = || {
        let input = Fact::new("item", "invoice-0001", json!({"qty":7}));
        measure(|| {
            let output = engine.execute(black_box(input)).expect("commands fit");
            assert_eq!(output.stats.visits, width);
            assert_eq!(output.stats.selected, 1);
            assert_eq!(output.matched[0].bindings.len(), width);
            assert_eq!(output.commands.len(), count);
            assert!(
                output
                    .commands
                    .iter()
                    .all(|item| item.bindings.len() == width)
            );
            drop(black_box(output));
        })
    };
    for _ in 0..3 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 15, _>(|_| run());
    samples.sort_unstable();
    println!("{label}/{width}/{count}\t{:?}", samples[7]);
}

fn main() {
    let empty = json!({"type":"invoke","name":"save"});
    let read = json!({"type":"invoke","name":"save","args":{"qty":"{{x0.qty}}"}});
    for width in [1, 16, 128, 512] {
        sample("none", width, 0, &empty);
        for count in [1, 16] {
            sample("empty", width, count, &empty);
            sample("read", width, count, &read);
        }
    }
    sample("empty", 128, 64, &empty);
    sample("read", 128, 64, &read);
}
