//! Compare owned projections against borrowed inputs under two slot limits.
use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::json;

#[path = "../src/meter.rs"]
mod meter;

fn sample(name: &str, source: &str, limits: Limits) -> Result<(), Error> {
    let mut vars = Vec::new();
    let mut terms = Vec::new();
    for i in 0..48 {
        let expression = match (source, i) {
            ("v0[0]", 0) => "[o.text]",
            _ => source,
        };
        vars.push(json!({"name":format!("v{i}"),"expression":expression}));
        terms.push(format!("exists(v{i})"));
    }
    let engine = Compiler::with_limits(limits).compile(json!({
        "schemaVersion":"1.0","id":"s","rules":[{
            "id":"r","vars":vars,"when":[{"type":"order","as":"o","where":terms.join(" && ")}],
            "then":[]
        }]
    }))?;
    let input = Fact::new("order", "o", json!({"text":"x".repeat(1_048_576)}));
    meter::reset();
    let result = engine.execute(input);
    let alloc = meter::snapshot();
    let status = match &result {
        Ok(decision) => {
            assert_eq!(decision.stats.hits, 1);
            "ok"
        }
        Err(error) => {
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.location().unwrap().path(), "variable bytes");
            error.path().expect("variable source")
        }
    };
    println!(
        "{name}\t{}\t{}\t{}\t{status}",
        limits.run.max_vars_bytes, alloc.calls, alloc.peak_bytes
    );
    Ok(())
}

fn main() -> Result<(), Error> {
    let mut generous = Limits::default();
    generous.run.max_vars_bytes = 128 * 1024 * 1024;
    println!("case\tlimit\tallocations\tpeak_bytes\tresult");
    for (name, source) in [
        ("borrowed", "o.text"),
        ("root", "o"),
        ("array", "[o.text]"),
        ("local", "v0[0]"),
    ] {
        sample(name, source, generous)?;
        sample(name, source, Limits::default())?;
    }
    Ok(())
}
