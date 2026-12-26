//! Measure repeated bindings of one prebuilt fact, including output admission.
use std::hint::black_box;

use rules::{Compiler, Fact, Limits, error::Code};
use serde_json::json;

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

const LARGE: usize = 256 * 1024;
const SAMPLES: usize = 9;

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

#[derive(Clone, Copy)]
enum Case {
    Reject,
    Command,
    Accept,
}

fn sample(case: Case, count: usize) {
    let (name, bytes, limit) = match case {
        Case::Reject => ("reject", LARGE, 256),
        // Allow the matched record but not another copy in the command.
        Case::Command => ("command", LARGE, count * (LARGE + 64) + 256),
        Case::Accept => ("accept", 12, 1024 * 1024),
    };
    let label = format!("{name}/{count}");
    if std::env::args()
        .nth(1)
        .is_some_and(|filter| filter != label)
    {
        return;
    }
    let when: Vec<_> = (0..count)
        .rev()
        .map(|i| json!({"type":"item","as":format!("x{i}")}))
        .collect();
    let then = match case {
        Case::Command => json!([{"type":"invoke","name":"save"}]),
        _ => json!([]),
    };
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = limit;
    let engine = Compiler::with_limits(limits)
        .compile(json!({
            "schemaVersion":"1.0","id":"sample","rules":[{"id":"r","when":when,"then":then}]
        }))
        .expect("valid bindings");
    let run = || {
        let input = Fact::new("item", "x".repeat(bytes), json!({}));
        measure(|| {
            let result = engine.execute(black_box(input));
            if matches!(case, Case::Accept) {
                let decision = result.expect("decision fits");
                assert_eq!(decision.matched[0].bindings.len(), count);
                drop(black_box(decision));
            } else {
                let error = result.expect_err("staging should fail");
                assert_eq!(error.code(), Code::ResourceLimitExceeded);
                assert_eq!(error.location().unwrap().path(), "decision bytes");
                assert_eq!(error.rule_id(), Some("r"));
                let path = matches!(case, Case::Command).then_some("rules[0].then[0]");
                assert_eq!(error.path(), path);
            }
        })
    };
    for _ in 0..2 {
        run();
    }
    let mut samples = std::array::from_fn::<_, SAMPLES, _>(|_| run());
    samples.sort_unstable();
    let median = samples[SAMPLES / 2];
    #[cfg(feature = "alloc")]
    println!("{label}\t{}\t{}", median.0, median.1);
    #[cfg(not(feature = "alloc"))]
    println!("{label}\t{median}");
}

fn main() {
    for count in [1, 16, 128] {
        sample(Case::Reject, count);
        sample(Case::Accept, count);
    }
    sample(Case::Command, 16);
}
