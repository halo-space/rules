//! Live allocations while an expression waits for its next operand.
use rules::{Compiler, Error, Fact, Limits};
use serde_json::json;

#[path = "../src/meter.rs"]
mod meter;

fn run(label: &str, expression: &str, count: usize, mut compiler: Compiler) -> Result<(), Error> {
    let mut vars = vec![json!({"name":"v0","expression":"true"})];
    for i in 1..count {
        vars.push(json!({"name":format!("v{i}"), "expression":expression.replace('$', &format!("v{}",i-1))}));
    }
    compiler.register("last", 2, |args| Ok(args[1].clone()))?;
    let engine = compiler.compile(json!({
        "schemaVersion":"1.0","id":"s","rules":[{
            "id":"r","vars":vars,"when":[{"type":"order","as":"o","where":format!("exists(v{})",count-1)}],
            "then":[]
        }]
    }))?;
    let input = Fact::new("order", "o", json!({"text":"x".repeat(1_048_576)}));
    meter::reset();
    let result = engine.execute(input);
    let alloc = meter::snapshot();
    let outcome = match result {
        Ok(decision) => format!("hits={}", decision.stats.hits),
        Err(error) => format!("{:?} @ {}", error.code(), error.path().unwrap_or("-")),
    };
    println!(
        "{label}\t{count}\t{}\t{}\t{outcome}",
        alloc.calls, alloc.peak_bytes
    );
    Ok(())
}

fn main() -> Result<(), Error> {
    println!("case\tdepth\tallocations\tpeak_bytes\tresult");
    for (label, expression) in [
        ("list", "list.contains([o.text], $)"),
        ("binary", "[o.text] == $"),
        ("array", "list.length([o.text, $]) == 2"),
        ("custom", "last(o.text, $)"),
        ("nested", "list.contains([[o.text]], $)"),
        ("skip", "true || list.contains([o.text], $)"),
        ("trim", "string.trim(o.text) == $"),
        ("owned", "string.upper(o.text) == $"),
    ] {
        run(label, expression, 48, Compiler::new())?;
    }
    let expression = "string.upper(o.text) == $";
    run("owned", expression, 80, Compiler::new())?;
    let mut limits = Limits::default();
    limits.run.max_pending_bytes = 64 * 1024 * 1024;
    run("bounded", expression, 80, Compiler::with_limits(limits))?;
    limits.run.max_pending_bytes = usize::MAX;
    run("off", expression, 80, Compiler::with_limits(limits))
}
