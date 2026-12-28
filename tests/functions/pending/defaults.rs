use std::sync::{Arc, Mutex};

use rules::{Compiler, Error, Fact};
use serde_json::json;

use super::{limit, limits, order, source};

const MIB: usize = 1024 * 1024;

// The last group either holds no bytes or a single digit while reading 0.
fn nested(name: &str, tail: &str) -> String {
    (0..16).fold(tail.to_owned(), |inner, _| {
        format!("list.length([string.upper({name}),{inner}])")
    })
}

fn excess(err: &Error, max: usize, path: &str) {
    limit(err, "pending bytes", path);
    assert_eq!(
        err.message(),
        format!(
            "pending bytes limit exceeded: maximum {max}, attempted {}",
            max + 1
        )
    );
}

#[test]
fn phase_defaults_accept_the_boundary_and_reject_one_more_byte() -> Result<(), Error> {
    let compiler = Compiler::new();
    let compile = |tail| {
        compiler.compile(json!({"schemaVersion":"1.0","id":"static","payloads":[
            {"name":"text","value":"x".repeat(MIB-2)},
            {"name":"n","expression":nested("text",tail)}
        ],"rules":[{"id":"check","when":[{"type":"order","as":"o","where":"n == 2"}],"then":[]}]}))
    };
    assert_eq!(compile("0")?.execute(order())?.stats.hits, 1);
    let error = compile("list.length([1+0,0])").unwrap_err();
    excess(&error, 16 * MIB, "payloads[1].expression");
    assert_eq!(error.rule_id(), None);

    let run = |tail| {
        let expr = format!("{} == 2", nested("o.text", tail));
        compiler.compile(source(&expr))?.execute(Fact::new(
            "order",
            "a",
            json!({"text":"x".repeat(2*MIB-2)}),
        ))
    };
    assert_eq!(run("0")?.stats.hits, 1);
    let error = run("list.length([1+0,0])").unwrap_err();
    excess(&error, 32 * MIB, "rules[0].when[0].where");
    assert_eq!(error.rule_id(), Some("check"));
    Ok(())
}

#[test]
fn nested_calls_use_exact_charges_even_after_a_known_fit() -> Result<(), Error> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = calls.clone();
    let mut config = limits(5);
    config.run.max_value_bytes = 5;
    let mut compiler = Compiler::with_limits(config);
    compiler.register("tap", 1, move |args| {
        log.lock().unwrap().push(args[0].as_u64().unwrap());
        Ok(args[0].clone())
    })?;
    let run = |expr| compiler.compile(source(expr))?.execute(order());
    // The outer left result fits even at its single-value bound. Nested
    // suspension must count the actual two bytes, not zero or five.
    let valid = "tap(12) + (tap(345) + tap(6)) == 363";
    assert_eq!(run(valid)?.stats.hits, 1);
    assert_eq!(std::mem::take(&mut *calls.lock().unwrap()), [12, 345, 6]);
    let err = run("tap(123) + (tap(345) + tap(6)) == 474").unwrap_err();
    excess(&err, 5, "rules[0].when[0].where");
    assert_eq!(std::mem::take(&mut *calls.lock().unwrap()), [123, 345]);
    assert_eq!(run(valid)?.stats.hits, 1);
    assert_eq!(*calls.lock().unwrap(), [12, 345, 6]);
    Ok(())
}

#[test]
fn opting_out_is_local_and_does_not_disable_value_checks() -> Result<(), Error> {
    let rule = json!({"schemaVersion":"1.0","id":"s","payloads":[
        {"name":"n","expression":"1 + 1 == 2"}],
        "rules":[{"id":"r","when":[{"type":"order","as":"o","where":"n && string.upper(o.id) == 'A'"}],"then":[]}]});
    let mut config = limits(usize::MAX);
    config.compile.max_pending_bytes = 0;
    let compile = |config| Compiler::with_limits(config).compile(rule.clone());
    limit(
        &compile(config).unwrap_err(),
        "pending bytes",
        "payloads[0].expression",
    );
    config.compile.max_pending_bytes = usize::MAX;
    config.run.max_pending_bytes = 0;
    limit(
        &compile(config)?.execute(order()).unwrap_err(),
        "pending bytes",
        "rules[0].when[0].where",
    );
    config.run.max_pending_bytes = usize::MAX;
    assert_eq!(compile(config)?.execute(order())?.stats.hits, 1);
    config.run.max_value_bytes = 4;
    let value = Fact::new("order", "long", json!({}));
    limit(
        &compile(config)?.execute(value).unwrap_err(),
        "value bytes",
        "rules[0].when[0].where",
    );
    Ok(())
}
