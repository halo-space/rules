use std::sync::{Arc, Mutex};

use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

use super::{order, source};

fn limit(error: &Error, resource: &str) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().expect("limit").path(), resource);
}

#[test]
fn every_argument_occurrence_pays_its_full_compact_size() -> Result<(), Error> {
    let items = json!([1, "界\n\"", {"x":true}]);
    let item = || Fact::new("order", "a", json!({"x":items}));
    for (condition, args) in [
        ("list.contains(o.x, 1)", json!([items, 1])),
        ("list.length(o.x) == 3", json!([items])),
        ("!list.contains([], o.x)", json!([[], items])),
        ("list.contains([o.x], o.x)", json!([[items], items])),
    ] {
        let bytes = serde_json::to_vec(&args).unwrap().len();
        let run = |max| {
            let mut limits = Limits::default();
            limits.run.max_args_bytes = max;
            Compiler::with_limits(limits)
                .compile(source(condition))?
                .execute(item())
        };
        assert_eq!(run(bytes)?.stats.hits, 1);
        let error = run(bytes - 1).expect_err("one byte short");
        limit(&error, "argument bytes");
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
    }
    Ok(())
}

#[test]
fn static_lists_and_results_keep_separate_limits() -> Result<(), Error> {
    let prepare = |max| {
        let mut limits = Limits::default();
        limits.compile.max_args_bytes = max;
        limits.run.max_args_bytes = 0;
        Compiler::with_limits(limits).compile(json!({
            "schemaVersion":"1.0","id":"list",
            "payloads":[{"name":"items","value":[1,2]},
                        {"name":"found","expression":"list.contains(items, 1)"}],
            "rules":[{"id":"r","when":[{"type":"order","as":"o","where":"found"}],"then":[]}]
        }))
    };
    assert_eq!(prepare(9)?.execute(order())?.stats.hits, 1);
    let error = prepare(8).expect_err("[[1,2],1] needs nine bytes");
    limit(&error, "argument bytes");
    assert_eq!(error.path(), Some("payloads[1].expression"));

    let mut limits = Limits::default();
    limits.run.max_value_bytes = 4;
    let engine = Compiler::with_limits(limits).compile(source("list.contains([], 1)"))?;
    limit(
        &engine.execute(order()).expect_err("false needs five bytes"),
        "value bytes",
    );
    Ok(())
}

#[test]
fn charge_in_order_and_only_check_types_after_collection() -> Result<(), Error> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let run = |max, condition: &str| {
        let mut limits = Limits::default();
        limits.run.max_args_bytes = max;
        let mut compiler = Compiler::with_limits(limits);
        for (name, result) in [("left", Value::Null), ("right", json!(1))] {
            let log = Arc::clone(&log);
            compiler.register(name, 0, move |_| {
                log.lock().unwrap().push(name);
                Ok(result.clone())
            })?;
        }
        compiler.compile(source(condition))?.execute(order())
    };
    let call = "list.contains(left(), right())";
    for (max, expected) in [(2, vec![]), (6, vec!["left"]), (7, vec!["left", "right"])] {
        let error = run(max, call).expect_err("arguments exceed budget");
        limit(&error, "argument bytes");
        assert_eq!(std::mem::take(&mut *log.lock().unwrap()), expected);
    }
    let error = run(8, call).expect_err("null list");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(
        error.message(),
        "function `list.contains` expects array, found null"
    );
    assert_eq!(std::mem::take(&mut *log.lock().unwrap()), ["left", "right"]);
    let error = run(32, "list.contains(null, 1 / 0)").expect_err("second argument fails first");
    assert!(error.message().contains("division by zero"));
    assert_eq!(run(0, &format!("true || {call}"))?.stats.hits, 1);
    assert_eq!(run(0, &format!("false && {call}"))?.stats.hits, 0);
    assert!(log.lock().unwrap().is_empty());
    Ok(())
}

#[test]
fn nested_calls_and_lazy_values_stay_with_their_candidate() -> Result<(), Error> {
    let mut compiler = Compiler::new();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&calls);
    compiler.register("watch", 1, move |args| {
        log.lock().unwrap().push(args[0].clone());
        Ok(args[0].clone())
    })?;
    let engine = compiler.compile(json!({
        "schemaVersion":"1.0","id":"local","rules":[{
            "id":"r","vars":[
                {"name":"xs","expression":"watch(o.items)"},
                {"name":"key","expression":"watch(o.key)"}
            ],
            "when":[{"type":"order","as":"o",
                "where":"list.contains(xs, key) && list.contains([list.length(xs)], watch(2))"}],
            "then":[]
        }]
    }))?;
    let item = |id, first| Fact::new("order", id, json!({"items":[first,"bad"],"key":1}));
    let result = engine.execute(item("hit", 1))?;
    assert_eq!(result.stats.hits, 1);
    assert_eq!(
        std::mem::take(&mut *calls.lock().unwrap()),
        [json!([1, "bad"]), json!(1), json!(2)]
    );
    let error = engine
        .execute(item("bad", 0))
        .expect_err("type error after a miss");
    assert_eq!(
        error.message(),
        "cannot compare string and number for equality"
    );
    calls.lock().unwrap().clear();
    let result = engine.execute(vec![
        Fact::new("order", "a", json!({"items":[2,3],"key":1})),
        Fact::new("order", "b", json!({"items":[4,5],"key":4})),
    ])?;
    assert_eq!(result.stats.hits, 1);
    assert_eq!(
        *calls.lock().unwrap(),
        [json!([2, 3]), json!(1), json!([4, 5]), json!(4), json!(2)]
    );
    Ok(())
}
