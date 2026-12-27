//! Time full actions separately from counting allocations and live heap bytes.
use std::hint::black_box;

use rules::{Compiler, Fact, Limits, error::Code};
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

fn sample(
    name: &str,
    action: &Value,
    input: &Fact,
    max: usize,
    error: Option<(Code, Option<&str>)>,
) {
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = max;
    let engine = Compiler::with_limits(limits)
        .compile(json!({"schemaVersion":"1.0","id":"actions","rules":[{
            "id":"copy","when":[{"type":"item","as":"i"}],"then":[action]
        }]}))
        .expect("valid action");
    let run = || {
        let fact = input.clone();
        measure(|| {
            let result = engine.execute(black_box(fact));
            if let Some((code, path)) = error {
                let failure = result.expect_err("rejected action");
                assert_eq!(failure.code(), code, "{name}");
                assert_eq!(failure.path(), path, "{name}");
                if code == Code::ResourceLimitExceeded {
                    assert_eq!(failure.location().unwrap().path(), "decision bytes");
                }
            } else {
                let decision = result.expect("admitted action");
                assert_eq!(decision.stats.actions, 1);
                drop(black_box(decision));
            }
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
    let assign = json!({"type":"assign","target":"i.dest","value":"i.src"});
    let event = json!({"type":"event","event":"send","payload":{"value":"{{i.src}}"}});
    let command = json!({"type":"invoke","name":"save","args":{"value":"{{i.src}}"}});
    let text = json!({"type":"event","event":"send","payload":{"value":"x={{i.src}}"}});
    let list = json!({"type":"event","event":"send","payload":{"value":"{{[i.src,i.src]}}"}});
    let input = |value: Value| Fact::new("item", "a", json!({"src":value}));
    let large = input(json!("x".repeat(262_144)));
    let small = input(json!(42));
    let rows = input(json!(
        (0..512)
            .map(|i| json!({"id":i,"data":[i]}))
            .collect::<Vec<_>>()
    ));
    let root = "rules[0].then[0]";
    let field = "rules[0].then[0].payload.value";
    let bytes = Code::ResourceLimitExceeded;
    for (label, action, path) in [
        ("assign", &assign, root),
        ("event", &event, field),
        ("command", &command, "rules[0].then[0].args.value"),
        ("text", &text, field),
        ("list", &list, field),
    ] {
        sample(&format!("{label}/small"), action, &small, 1024, None);
        for (kind, fact) in [("text", &large), ("rows", &rows)] {
            let case = format!("{label}/{kind}");
            sample(&format!("{case}/ok"), action, fact, 4 * 1024 * 1024, None);
            sample(
                &format!("{case}/reject"),
                action,
                fact,
                1024,
                Some((bytes, Some(path))),
            );
        }
    }
    // Complete the action before the final decision including the facts fails.
    for (name, action) in [("assign", &assign), ("event", &event)] {
        sample(
            &format!("{name}/final"),
            action,
            &large,
            300_000,
            Some((bytes, None)),
        );
    }
    let missing = json!({"type":"assign","target":"i.missing.dest","value":"i.src"});
    sample(
        "assign/target",
        &missing,
        &large,
        1024,
        Some((Code::ActionTargetNotFound, Some(root))),
    );
}
