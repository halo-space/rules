use std::sync::{Arc, Mutex};

use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

use super::{limit, row, source};

#[test]
fn collect_in_order_before_the_first_comparison() -> Result<(), Error> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut compiler = Compiler::new();
    let calls = log.clone();
    compiler.register("tap", 1, move |args| {
        calls.lock().unwrap().push(args[0].clone());
        Ok(args[0].clone())
    })?;
    let run = |condition: &str| {
        compiler
            .compile(source(condition, &Value::Null))?
            .execute(row("a", 1))
    };
    let take = || std::mem::take(&mut *log.lock().unwrap());
    for (op, hits) in [("in", 1), ("not in", 0)] {
        let check = format!("tap(r.key) {op} [tap(0), tap(1), tap('bad')]");
        assert_eq!(run(&check)?.stats.hits, hits);
        assert_eq!(take(), [json!(1), json!(0), json!(1), json!("bad")]);
        assert_eq!(run(&format!("true || ({check})"))?.stats.hits, 1);
        assert_eq!(run(&format!("false && ({check})"))?.stats.hits, 0);
        assert_eq!(take(), Vec::<Value>::new());

        for first in ["1", "'bad'"] {
            let failure = run(&format!("tap(1) {op} [{first}, tap(2) / 0, tap(3)]")).unwrap_err();
            assert_eq!(failure.code(), Code::ExpressionEvaluation);
            assert_eq!(failure.message(), "division by zero");
            assert_eq!(failure.path(), Some("rules[0].when[0].where"));
            assert_eq!(take(), [json!(1), json!(2)]);
        }
    }
    assert_eq!(
        run("list.contains([tap(0),tap(1),tap('bad')],tap(1))")?
            .stats
            .hits,
        1
    );
    assert_eq!(take(), [json!(0), json!(1), json!("bad"), json!(1)]);
    Ok(())
}

#[test]
fn repeated_fields_pay_every_byte_even_after_a_hit() -> Result<(), Error> {
    let text = "界\n\"".repeat(128);
    let bytes = serde_json::to_vec(&[&text, &text, &text]).unwrap().len();
    for (op, hits) in [("in", 1), ("not in", 0)] {
        let run = |max| {
            let mut limits = Limits::default();
            limits.run.max_value_bytes = max;
            limits.run.max_pending_bytes = 0;
            limits.run.max_args_bytes = 0;
            let condition = format!("r.text {op} [r.text, r.text, r.text]");
            Compiler::with_limits(limits)
                .compile(source(&condition, &Value::Null))?
                .execute(Fact::new("row", "a", json!({"text":text})))
        };
        assert_eq!(run(bytes)?.stats.hits, hits);
        limit(&run(bytes - 1).unwrap_err(), "value bytes");
    }
    Ok(())
}

#[test]
fn array_depth_pending_bytes_and_result_size_are_independent() -> Result<(), Error> {
    let run = |expr: &str, depth, pending, bytes| {
        let mut limits = Limits::default();
        limits.run.max_value_depth = depth;
        limits.run.max_pending_bytes = pending;
        limits.run.max_value_bytes = bytes;
        Compiler::with_limits(limits)
            .compile(source(expr, &Value::Null))?
            .execute(row("a", 1))
    };
    for op in ["in", "not in"] {
        let tail = format!("1 {op} [1, [r.key]]");
        limit(&run(&tail, 1, 0, 7).unwrap_err(), "value depth");
        let nested = format!("[r.key] {op} [[r.key]]");
        limit(&run(&nested, 2, 1, 5).unwrap_err(), "pending bytes");
        assert_eq!(run(&nested, 2, 2, 5)?.stats.hits, usize::from(op == "in"));
    }
    assert_eq!(run("1 in [1]", 1, 0, 4)?.stats.hits, 1);
    limit(&run("1 not in [1]", 1, 0, 4).unwrap_err(), "value bytes");
    Ok(())
}

#[test]
fn nested_members_do_not_reuse_unvisited_siblings() -> Result<(), Error> {
    let run = |expr: &str| {
        Compiler::new()
            .compile(source(expr, &Value::Null))?
            .execute(Fact::new(
                "row",
                "a",
                json!({
                    "key":[["a",2],true],"wrong":[["b","bad"],0],
                    "name":" a ","items":[[["b","bad"],0],[["a",2],true],null]
                }),
            ))
    };
    for expr in [
        "r.key in [[[r.type, 'bad'], 0], [[r.id, 2.0], true], null]",
        "[[string.trim(r.name), 2], true] in [r.wrong, r.key, null]",
        "[[r.id, 2], true] in r.items",
        "list.contains([r.wrong, [[r.id, 2.0], true], null], r.key)",
        "[r.id] not in [[], [r.type], [1, 2]]",
        "r.id in [string.trim(r.name), null]",
        "[] in [[], null]",
        "[] not in []",
    ] {
        assert_eq!(run(expr)?.stats.hits, 1, "{expr}");
    }
    for expr in [
        "1 not in [r.id, 1]",
        "[1] in [[r.id], [1]]",
        "list.contains([[r.id]], [1])",
    ] {
        let error = run(expr).unwrap_err();
        assert_eq!(
            error.message(),
            "cannot compare string and number for equality"
        );
    }
    Ok(())
}

#[test]
fn a_pending_or_call_limit_stops_the_tail_before_comparison() -> Result<(), Error> {
    let log = Arc::new(Mutex::new(Vec::new()));
    for (pending, calls, resource, expected) in [
        (0, 3, "pending bytes", vec![1]),
        (1, 3, "pending bytes", vec![1, 1]),
        (2, 2, "function calls", vec![1, 1]),
    ] {
        let mut limits = Limits::default();
        limits.run.max_pending_bytes = pending;
        limits.run.max_calls = calls;
        let mut compiler = Compiler::with_limits(limits);
        let seen = log.clone();
        compiler.register("tap", 1, move |args| {
            seen.lock().unwrap().push(args[0].as_u64().unwrap());
            Ok(args[0].clone())
        })?;
        for op in ["in", "not in"] {
            let expr = format!("tap(1) {op} [tap(1), tap(2)]");
            let engine = compiler.compile(source(&expr, &Value::Null))?;
            limit(&engine.execute(row("a", 1)).unwrap_err(), resource);
            assert_eq!(std::mem::take(&mut *log.lock().unwrap()), expected);
        }
    }
    Ok(())
}

#[test]
fn static_lists_still_pay_for_repeated_references() -> Result<(), Error> {
    let prepare = |bytes| {
        let mut limits = Limits::default();
        limits.compile.max_payload_bytes = bytes;
        Compiler::with_limits(limits).compile(json!({
            "schemaVersion":"1.0","id":"static","payloads":[
                {"name":"key","value":"ok"},
                {"name":"found","expression":"key in [key, key]"}
            ],
            "rules":[{"id":"r","when":[{"type":"row","as":"r","where":"found"}],"then":[]}]
        }))
    };
    // ["ok","ok"] takes 11 bytes, even though the retained string and boolean take 8.
    assert_eq!(prepare(11)?.execute(row("a", 1))?.stats.hits, 1);
    let error = prepare(10).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), "payload bytes");
    assert_eq!(error.path(), Some("payloads[1].expression"));
    Ok(())
}
