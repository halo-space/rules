use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

#[test]
fn preparation_and_each_batch_item_get_fresh_counters() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let mut limits = Limits::default();
    limits.compile.max_calls = 1;
    limits.run.max_calls = 1;
    limits.compile.max_call_bytes = 2;
    limits.run.max_call_bytes = 2;
    limits.compile.max_args_bytes = 4;
    limits.run.max_args_bytes = 4;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("copy", 1, move |args| {
        seen.fetch_add(1, Ordering::Relaxed);
        Ok(args[0].clone())
    })?;
    let engine = compiler.compile(json!({"schemaVersion":"1.0","id":"phases",
        "payloads":[{"name":"min","expression":"copy(10)"},
                    {"name":"flag","expression":"true || copy(1) == 1"}],
        "rules":[{"id":"check","vars":[{"name":"n","expression":"copy(o.amount)"}],
            "when":[{"type":"order","as":"o","where":"flag && (o.skip || (n >= min && n == o.amount))"}],"then":[]}]
    }))?;
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let fact = |id, skip| Fact::new("order", id, json!({"skip":skip,"amount":12}));
    let mut items = engine.batch([
        vec![fact("a", true)],
        vec![fact("b", false), fact("c", false)],
        vec![fact("d", false)],
    ]);
    assert_eq!(items.next().expect("short circuit")?.matched.len(), 1);
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let err = items
        .next()
        .expect("two facts")
        .expect_err("second callback denied");
    assert_eq!(err.location().expect("limit").path(), "function calls");
    assert_eq!(err.path(), Some("rules[0].vars[0].expression"));
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    assert_eq!(items.next().expect("fresh item")?.matched.len(), 1);
    assert_eq!(calls.load(Ordering::Relaxed), 3);
    Ok(())
}

#[test]
fn payload_storage_and_intermediate_values_use_different_caps() -> Result<(), Error> {
    let input = json!({"schemaVersion":"1.0","id":"values",
        "payloads":[{"name":"list","expression":"[10,20]"}],
        "rules":[{"id":"check","when":[{"type":"order","as":"o","where":"list.length(list) == 2"}],"then":[]}]
    });
    let compile = |max_payload_bytes, max_value_bytes| {
        let mut limits = Limits::default();
        limits.compile.max_payload_bytes = max_payload_bytes;
        limits.run.max_value_bytes = max_value_bytes;
        Compiler::with_limits(limits).compile(input.clone())
    };
    let err = compile(6, 7).expect_err("seven payload bytes");
    assert_eq!(
        err.location().expect("payload limit").path(),
        "payload bytes"
    );
    let fact = || Fact::new("order", "a", json!({}));
    let err = compile(7, 6)?
        .execute(fact())
        .expect_err("seven runtime bytes");
    assert_eq!(err.location().expect("value limit").path(), "value bytes");
    assert_eq!(compile(7, 7)?.execute(fact())?.matched.len(), 1);
    Ok(())
}

#[test]
fn static_and_dynamic_calls_obey_their_own_limits() -> Result<(), Error> {
    let input = json!({"schemaVersion":"1.0","id":"phases",
        "payloads":[{"name":"min","expression":"copy(10)"}],
        "rules":[{"id":"r","when":[{"type":"order","as":"o","where":"copy(o.amount) == min"}],"then":[]}]
    });
    let build = |limits| {
        let mut compiler = Compiler::with_limits(limits);
        compiler.register("copy", 1, |args| Ok(args[0].clone()))?;
        compiler.compile(input.clone())
    };
    let order = || Fact::new("order", "a", json!({"amount":10}));
    let mut limits = Limits::default();
    limits.run.max_calls = 0;
    let err = build(limits)?
        .execute(order())
        .expect_err("blocked during matching");
    assert_eq!(err.location().expect("limit").path(), "function calls");
    assert_eq!(err.path(), Some("rules[0].when[0].where"));

    limits.run.max_calls = 1;
    limits.compile.max_calls = 0;
    let err = build(limits).expect_err("blocked during preparation");
    assert_eq!(err.location().expect("limit").path(), "function calls");
    assert_eq!(err.path(), Some("payloads[0].expression"));

    limits.compile.max_calls = 1;
    limits.compile.max_call_bytes = 2;
    limits.run.max_call_bytes = 1;
    let err = build(limits)?
        .execute(order())
        .expect_err("runtime result too large");
    assert_eq!(
        err.location().expect("limit").path(),
        "function result bytes"
    );
    assert_eq!(err.path(), Some("rules[0].when[0].where"));
    limits.run.max_call_bytes = 2;
    limits.compile.max_call_bytes = 1;
    let err = build(limits).expect_err("static result too large");
    assert_eq!(
        err.location().expect("limit").path(),
        "function result bytes"
    );
    Ok(())
}

#[test]
fn runtime_results_use_value_depth_independently_of_parser_depth() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.compile.max_expression_depth = 3;
    limits.run.max_value_depth = 4;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("deep", 0, |_| Ok(json!([[[[1]]]])))?;
    let mut input = json!({"schemaVersion":"1.0","id":"depth",
        "rules":[{"id":"r","when":[{"type":"order","as":"o"}],
            "then":[{"type":"assign","target":"o.result","value":"deep()"}]}]
    });
    let engine = compiler.compile(input.clone())?;
    let output = engine.execute(Fact::new("order", "a", json!({})))?;
    assert_eq!(output.facts[0].data["result"], json!([[[[1]]]]));
    input["payloads"] = json!([{"name":"initial","expression":"deep()"}]);
    let err = compiler
        .validate(input)
        .expect_err("static result exceeds compile depth");
    assert_eq!(
        err.location().expect("limit").path(),
        "function result depth"
    );
    assert_eq!(err.path(), Some("payloads[0].expression"));
    Ok(())
}

#[test]
fn both_phases_discard_deep_host_results_even_with_relaxed_limits() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.compile.max_expression_depth = usize::MAX;
    limits.run.max_value_depth = usize::MAX;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("deep", 0, |_| {
        Ok((0..20_000).fold(Value::Null, |v, _| Value::Array(vec![v])))
    })?;
    let mut input = json!({"schemaVersion":"1.0","id":"depth","rules":[{
        "id":"r","when":[{"type":"order","as":"o","where":"o.skip || deep()"}],"then":[]
    }]});
    let engine = compiler.compile(input.clone())?;
    let order = |skip| Fact::new("order", "a", json!({"skip": skip}));
    let run = engine.execute(order(false)).unwrap_err();
    assert_eq!(run.path(), Some("rules[0].when[0].where"));
    assert_eq!(engine.execute(order(true))?.matched.len(), 1);

    input["payloads"] = json!([{"name":"initial","expression":"deep()"}]);
    let prepare = compiler.validate(input).unwrap_err();
    assert_eq!(prepare.path(), Some("payloads[0].expression"));
    for error in [run, prepare] {
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.location().unwrap().path(), "function result depth");
        assert!(error.message().contains("maximum 127"));
    }
    Ok(())
}
