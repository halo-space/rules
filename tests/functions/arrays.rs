use std::sync::{Arc, Mutex};

use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::json;

use super::{order, source};

fn run(condition: &str, limits: &Limits, expected: &[u64]) -> Result<usize, Error> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&calls);
    let mut compiler = Compiler::with_limits(*limits);
    compiler.register("tap", 1, move |args| {
        let n = args[0].as_u64().expect("integer argument");
        log.lock().unwrap().push(n);
        if n == 9 {
            return Err("rejected".into());
        }
        Ok(args[0].clone())
    })?;
    let result = compiler.compile(source(condition))?.execute(order());
    assert_eq!(*calls.lock().unwrap(), expected, "{condition}");
    result.map(|d| d.stats.hits)
}

fn limit(error: &Error, name: &str) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), name);
    assert_eq!(error.path(), Some("rules[0].when[0].where"));
}

#[test]
fn both_arrays_finish_before_comparison() -> Result<(), Error> {
    let limits = Limits::default();
    for op in ["==", "!="] {
        let compare = |a: &str, b: &str| format!("{a} {op} {b}");
        let expr = compare("[tap(1),tap(2)]", "[tap(3),tap(4)]");
        assert_eq!(run(&expr, &limits, &[1, 2, 3, 4])?, usize::from(op == "!="));
        for (left, right, calls) in [
            ("[tap(1)]", "[true,tap(9)]", &[1, 9][..]),
            ("[tap(1),tap(2)]", "[false,tap(9)]", &[1, 2, 9]),
            ("[tap(9)]", "[tap(1)]", &[9]),
        ] {
            let expr = compare(left, right);
            let error = run(&expr, &limits, calls).unwrap_err();
            assert_eq!(error.code(), Code::ExpressionEvaluation);
            assert!(error.message().contains("rejected"));
            assert_eq!(run(&format!("true || {expr}"), &limits, &[])?, 1);
            assert_eq!(run(&format!("false && {expr}"), &limits, &[])?, 0);
        }
    }
    Ok(())
}

#[test]
fn pending_bytes_include_framing_and_owned_results() -> Result<(), Error> {
    // The left side holds three framing bytes and one owned digit.
    // The first call on the right keeps one more digit until its sibling runs.
    let expr = "[tap(1),o.id] != [tap(2),tap(3)]";
    let mut limits = Limits::default();
    for (max, calls) in [(3, &[1][..]), (4, &[1, 2])] {
        limits.run.max_pending_bytes = max;
        limit(&run(expr, &limits, calls).unwrap_err(), "pending bytes");
    }
    limits.run.max_pending_bytes = 5;
    assert_eq!(run(expr, &limits, &[1, 2, 3])?, 1);
    limits.run.max_calls = 2;
    limit(&run(expr, &limits, &[1, 2]).unwrap_err(), "function calls");
    Ok(())
}

#[test]
fn repeated_fields_keep_logical_size_and_depth_checks() -> Result<(), Error> {
    let text = "界\n\"".repeat(1024);
    let bytes = serde_json::to_vec(&json!([[text, text]])).unwrap().len();
    let input = source("[[o.text,o.text]] == [[o.text,o.text]]");
    let execute = |max, depth| {
        let mut limits = Limits::default();
        limits.run.max_value_bytes = max;
        limits.run.max_value_depth = depth;
        Compiler::with_limits(limits)
            .compile(&input)?
            .execute(Fact::new("order", "a", json!({"text":text})))
    };
    assert_eq!(execute(bytes, 2)?.stats.hits, 1);
    limit(&execute(bytes - 1, 2).unwrap_err(), "value bytes");
    limit(&execute(bytes, 1).unwrap_err(), "value depth");

    let mut limits = Limits::default();
    limits.run.max_value_bytes = 4;
    assert_eq!(run("[] == []", &limits, &[])?, 1);
    limit(&run("[] != []", &limits, &[]).unwrap_err(), "value bytes");
    Ok(())
}

#[test]
fn static_arrays_use_the_compile_budget_before_comparing() -> Result<(), Error> {
    let input = json!({"schemaVersion":"1.0","id":"arrays","payloads":[
        {"name":"amount","value":42},
        {"name":"different","expression":"[] != [amount,amount]"}
    ],"rules":[{"id":"r","when":[{"type":"order","as":"o","where":"different"}],"then":[]}]});
    let build = |bytes| {
        let mut limits = Limits::default();
        limits.compile.max_payload_bytes = bytes;
        limits.run.max_value_bytes = 4;
        Compiler::with_limits(limits).compile(input.clone())
    };
    let bytes = b"[42,42]".len();
    assert_eq!(build(bytes)?.execute(order())?.stats.hits, 1);
    let error = build(bytes - 1).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("payloads[1].expression"));
    assert_eq!(error.location().unwrap().path(), "payload bytes");
    Ok(())
}
