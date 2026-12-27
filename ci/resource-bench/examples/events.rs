//! Complete event execution, including quota and byte rejection.
use std::hint::black_box;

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

#[derive(Debug, Clone, Copy)]
enum Case {
    Omitted,
    Empty,
    Field,
    Quota,
    Bytes,
}

fn sample(case: Case, width: usize, count: usize, bytes: usize) {
    let when = (0..width)
        .map(|i| json!({"type":"item","as":format!("x{i}")}))
        .collect::<Vec<_>>();
    let mut event = json!({"type":"event","event":"n".repeat(bytes)});
    let mut limits = Limits::default();
    match case {
        Case::Omitted => {}
        Case::Empty => event["payload"] = json!({}),
        Case::Field => event["payload"] = json!({"qty":"{{x0.qty}}"}),
        Case::Quota | Case::Bytes => {
            // The selected hit fits, but its first long event cannot fit.
            limits.run.max_decision_bytes = 16 * 1024;
            if matches!(case, Case::Quota) {
                limits.run.max_events = 0;
            }
        }
    }
    let engine = Compiler::with_limits(limits)
        .compile(json!({
            "schemaVersion":"1.0","id":"events","rules":[{
                "id":"price","when":when,"then":vec![event; count]
            }]
        }))
        .expect("valid event workload");
    let run = || {
        let input = Fact::new("item", "a", json!({"qty":7}));
        measure(|| {
            let result = engine.execute(black_box(input));
            match case {
                Case::Quota | Case::Bytes => {
                    let error = result.expect_err("first event rejected");
                    let resource = if matches!(case, Case::Quota) {
                        "events"
                    } else {
                        "decision bytes"
                    };
                    assert_eq!(error.code(), Code::ResourceLimitExceeded);
                    assert_eq!(error.location().unwrap().path(), resource);
                    assert_eq!(error.path(), Some("rules[0].then[0]"));
                }
                Case::Omitted | Case::Empty | Case::Field => {
                    let decision = result.expect("events fit");
                    assert_eq!(decision.stats.visits, width);
                    assert_eq!(decision.stats.selected, 1);
                    assert_eq!(decision.stats.events, count);
                    assert_eq!(decision.events.len(), count);
                    if let Some(first) = decision.events.first() {
                        assert_eq!(first.name.len(), bytes);
                        assert_eq!(
                            first.payload.as_object().unwrap().len(),
                            usize::from(matches!(case, Case::Field))
                        );
                    }
                    drop(black_box(decision));
                }
            }
        })
    };
    for _ in 0..4 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 21, _>(|_| run());
    samples.sort_unstable();
    println!("{case:?}/{width}/{count}/{bytes}\t{:?}", samples[10]);
}

fn main() {
    for width in [1, 128] {
        sample(Case::Omitted, width, 0, 8);
        for case in [Case::Omitted, Case::Empty, Case::Field] {
            for count in [1, 128] {
                sample(case, width, count, 8);
            }
        }
        for case in [Case::Quota, Case::Bytes] {
            sample(case, width, 1, 65_536);
        }
    }
    for case in [Case::Omitted, Case::Empty, Case::Field] {
        sample(case, 1, 16, 65_536);
    }
}
