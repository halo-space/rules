//! Observer retention for a rejected selection and a successful action loop.
use std::hint::black_box;

use rules::observer::{Collector, Event};
use rules::{Compiler, Fact, Limits, error::Code};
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

fn sample(id_bytes: usize, hits: usize, actions: usize, observed: bool) {
    let mut limits = Limits::default();
    if actions == 0 {
        // Even a rejected first record follows every selected hit notification.
        limits.run.max_decision_bytes = 16;
    }
    let assign = json!({"type":"assign","target":"o.qty","value":"1"});
    let engine = Compiler::with_limits(limits)
        .compile(json!({
            "schemaVersion":"1.0","id":"shop","rules":[{
                "id":"r".repeat(id_bytes),"when":[{"type":"item","as":"o"}],
                "then":vec![assign;actions]
            }]
        }))
        .expect("valid rule");

    let run = || {
        let facts = (0..hits)
            .map(|i| Fact::new("item", i.to_string(), json!({})))
            .collect::<Vec<_>>();
        measure(|| {
            let mut log = Collector::new();
            let result = if observed {
                engine.execute_with_observer(black_box(facts), &mut log)
            } else {
                engine.execute(black_box(facts))
            };
            if actions == 0 {
                assert_eq!(
                    result.as_ref().unwrap_err().code(),
                    Code::ResourceLimitExceeded
                );
            } else {
                assert_eq!(result.as_ref().unwrap().stats.actions, hits * actions);
            }
            if observed {
                assert_eq!(log.events().len(), 2 + hits + hits * actions);
                assert!(
                    matches!(log.events().last(), Some(Event::Error { .. })) == result.is_err()
                );
            }
            drop(black_box((log, result)));
        })
    };
    for _ in 0..2 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 9, _>(|_| run());
    samples.sort_unstable();
    let mode = if observed { "collect" } else { "silent" };
    println!("{mode}/{id_bytes}/{hits}/{actions}\t{:?}", samples[4]);
}

fn main() {
    for (bytes, hits, actions) in [
        (8, 1, 1),
        (8, 512, 0),
        (8, 1, 512),
        (65_536, 512, 0),
        (65_536, 1, 512),
    ] {
        for observed in [false, true] {
            sample(bytes, hits, actions, observed);
        }
    }
}
