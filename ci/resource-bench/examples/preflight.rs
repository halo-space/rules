//! Compare borrowed preflight with cloning to retain the original inputs.
use std::hint::black_box;

use rules::{Engine, Error, Fact};
use serde_json::json;

#[path = "preflight/errors.rs"]
mod errors;
#[path = "preflight/flow.rs"]
mod flow;
#[path = "../src/meter.rs"]
mod meter;

fn sample<E: std::fmt::Debug>(name: &str, check: impl Fn() -> Result<(), E>) {
    check().expect("warmup");
    let mut samples = std::array::from_fn::<_, 9, _>(|_| {
        meter::reset();
        check().expect("valid input");
        let alloc = meter::snapshot();
        (alloc.calls, alloc.peak_bytes)
    });
    samples.sort_unstable();
    let (calls, peak) = samples[samples.len() / 2];
    println!("{name}\t{calls}\t{peak}");
}

fn facts() -> Result<(), Error> {
    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"input","rules":[]}))?;
    let make =
        |id: usize, bytes| Fact::new("order", id.to_string(), json!({"text":"z".repeat(bytes)}));
    let fact = make(1, 1024 * 1024);
    let facts: Vec<_> = (0..128).map(|id| make(id, 8192)).collect();
    sample("fact/clone", || engine.check(black_box(&fact).clone()));
    sample("fact/borrow", || engine.check(black_box(&fact)));
    sample("group/clone", || engine.check(black_box(&facts).clone()));
    sample("group/borrow", || engine.check(black_box(facts.as_slice())));
    sample("batch/clone", || {
        engine
            .check_batch(black_box(&facts).iter().cloned())
            .collect()
    });
    sample("batch/borrow", || {
        engine.check_batch(black_box(&facts)).collect()
    });
    sample("chunks/clone", || {
        engine
            .check_batch(black_box(&facts).chunks(16).map(<[Fact]>::to_vec))
            .collect()
    });
    sample("chunks/borrow", || {
        engine.check_batch(black_box(&facts).chunks(16)).collect()
    });
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("errors") {
        return errors::run();
    }
    println!("case\tcalls\tpeak_bytes");
    facts()?;
    flow::run()?;
    Ok(())
}
