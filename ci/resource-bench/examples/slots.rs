//! Measure a fresh variable scope per nonempty prefix or selected action.
use std::hint::black_box;

use rules::{Engine, Fact};
use serde_json::{Value, json};

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

const WIDTH: usize = 128;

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

fn sample(label: &str, rule: Value, facts: &[Fact], visits: usize, actions: usize) {
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"slots","rules":[rule]
    }))
    .expect("valid sample");
    let run = || {
        let input = facts.to_vec();
        measure(|| {
            let output = engine.execute(black_box(input)).expect("sample succeeds");
            assert_eq!(output.stats.visits, visits);
            assert_eq!(output.stats.hits, actions);
            assert_eq!(output.stats.updates, actions);
            drop(black_box(output));
        })
    };
    for _ in 0..3 {
        run();
    }
    let mut samples = std::array::from_fn::<_, 15, _>(|_| run());
    samples.sort_unstable();
    println!("{label}\t{:?}", samples[7]);
}

fn main() {
    let mut prefixes = (0..WIDTH)
        .map(|i| Fact::new("user", i.to_string(), json!({"min":0})))
        .collect::<Vec<_>>();
    let orders = (0..WIDTH)
        .map(|i| Fact::new("order", i.to_string(), json!({"qty":1})))
        .collect::<Vec<_>>();
    prefixes.push(orders[0].clone());
    for (count, reads) in [
        (0, 0),
        (1, 0),
        (1, 1),
        (1024, 0),
        (1024, 1),
        (1024, 2),
        (1024, 8),
        (1024, 9),
        (1024, 1024),
    ] {
        let vars = (0..count)
            .map(|i| json!({"name":format!("v{i}"),"expression":"o.qty"}))
            .collect::<Vec<_>>();
        let value = match reads {
            0 => "o.qty".to_owned(),
            1 => format!("v{}", count - 1),
            _ => {
                let names = (count - reads..count)
                    .map(|i| format!("v{i}"))
                    .collect::<Vec<_>>();
                format!("list.length([{}])", names.join(","))
            }
        };
        let join = |condition: &str| {
            json!({
                "id":"join","vars":vars,"when":[{"type":"user","as":"u"},
                {"type":"order","as":"o","where":condition}],"then":[]
            })
        };
        sample(
            &format!("join/{count}/{reads}"),
            join(&format!("u.min > {value}")),
            &prefixes,
            WIDTH * 2,
            0,
        );
        if count == 1024 && reads == 0 {
            sample(
                "skip/1024/0",
                join("u.min > o.qty && v1023 > 0"),
                &prefixes,
                WIDTH * 2,
                0,
            );
        }
        let assign = json!({
            "id":"assign","vars":vars,"when":[{"type":"order","as":"o"}],
            "then":[{"type":"assign","target":"o.out","value":value}]
        });
        sample(
            &format!("action/{count}/{reads}"),
            assign,
            &orders,
            WIDTH,
            WIDTH,
        );
    }
}
