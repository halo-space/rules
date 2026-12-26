//! Run one rule with a variable chain. Measure executions independently of compilation.
use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{Compiler, Fact};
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

struct Case {
    name: &'static str,
    first: &'static str,
    step: &'static str,
    condition: &'static str,
    calls: usize,
}

fn sample(case: &Case, count: usize, data: &Value) {
    let mut vars = vec![json!({"name":"v0","expression":case.first})];
    for i in 1..count {
        let previous = format!("v{}", i - 1);
        vars.push(json!({"name":format!("v{i}"),"expression":case.step.replace('@', &previous)}));
    }
    let condition = case.condition.replace('@', &format!("v{}", count - 1));
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let mut compiler = Compiler::new();
    compiler
        .register("copy", 1, move |args| {
            seen.fetch_add(1, Ordering::Relaxed);
            Ok(args[0].clone())
        })
        .unwrap();
    let engine = compiler
        .compile(json!({
            "schemaVersion":"1.0","id":"aliases","rules":[{
                "id":"test","vars":vars,
                "when":[{"type":"item","as":"x","where":condition}],"then":[]
            }]
        }))
        .expect("valid chain");
    let run = || {
        let fact = Fact::new("item", "x", data.clone());
        calls.store(0, Ordering::Relaxed);
        let sample = measure(|| {
            let result = engine.execute(black_box(fact)).unwrap();
            assert_eq!(result.stats.hits, 1);
            black_box(result);
        });
        assert_eq!(calls.load(Ordering::Relaxed), case.calls);
        sample
    };
    for _ in 0..2 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 9, _>(|_| run());
    samples.sort_unstable();
    println!("{}/{}\t{:?}", case.name, count, samples[4]);
}

fn main() {
    let text = json!({"big":"x".repeat(256 * 1024)});
    let list = json!({"big":vec!["x".repeat(64); 2048]});
    let small = json!({"big":1});
    let direct = Case {
        name: "text",
        first: "x.big",
        step: "@",
        condition: "string.length(@) == 262144",
        calls: 0,
    };
    for count in [1, 16, 128] {
        sample(&direct, count, &text);
        sample(
            &Case {
                name: "list",
                condition: "@[0] == v0[0]",
                ..direct
            },
            count,
            &list,
        );
        sample(
            &Case {
                name: "host",
                first: "copy(x.big)",
                condition: "@ == v0",
                calls: 1,
                ..direct
            },
            count,
            &text,
        );
    }
    // Control: these expressions each construct another string.
    #[cfg(feature = "alloc")]
    sample(
        &Case {
            name: "computed",
            step: "string.upper(@)",
            ..direct
        },
        128,
        &text,
    );
    sample(
        &Case {
            name: "skip",
            first: "copy(x.big)",
            condition: "x.big > 0 || @ > 0",
            ..direct
        },
        128,
        &small,
    );
    sample(
        &Case {
            name: "sum",
            step: "@ + 1",
            condition: "@ == 128",
            ..direct
        },
        128,
        &small,
    );
    sample(
        &Case {
            name: "single",
            condition: "@ == 1",
            ..direct
        },
        1,
        &small,
    );
}
