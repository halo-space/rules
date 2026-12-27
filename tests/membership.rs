#[path = "membership/literal.rs"]
mod literal;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{
    Cache, Compiler, Error, Fact, Limits,
    error::{Code, Phase},
};
use serde_json::{Value, json};

fn source(condition: &str, items: &Value) -> Value {
    json!({
        "schemaVersion":"1.0", "id":"membership",
        "payloads":[{"name":"rhs","value":items}],
        "rules":[{"id":"check", "when":[{"type":"row","as":"r","where":condition}], "then":[]}]
    })
}

fn row(id: &str, key: i32) -> Fact {
    Fact::new("row", id, json!({"key":key}))
}

fn limit(err: &Error, name: &str) {
    assert_eq!(err.code(), Code::ResourceLimitExceeded);
    let location = err.location().expect("limit location");
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), name);
    assert_eq!(err.path(), Some("rules[0].when[0].where"));
}

#[test]
fn cached_plans_respect_each_run_budget() -> Result<(), Error> {
    let items = json!([1, 2, [3]]);
    let bytes = serde_json::to_vec(&items).unwrap().len();
    let input = source("r.key in rhs", &items).to_string();
    let cache = Cache::new(1)?;
    let run = |max_value_bytes, max_value_depth| {
        let mut limits = Limits::default();
        limits.run.max_value_bytes = max_value_bytes;
        limits.run.max_value_depth = max_value_depth;
        Compiler::with_limits(limits)
            .compile_cached(&input, &cache)?
            .execute(vec![row("first", 1), row("second", 2)])
    };

    assert_eq!(run(bytes, 2)?.matched.len(), 2);
    limit(&run(bytes - 1, 2).unwrap_err(), "value bytes");
    limit(&run(bytes - 1, 1).unwrap_err(), "value depth");
    assert_eq!(run(bytes, 2)?.matched.len(), 2);
    Ok(())
}

#[test]
fn checks_follow_arrays_not_paths_or_needles() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_value_bytes = 5;
    let compiler = Compiler::with_limits(limits);
    let engine = compiler.compile(source("r.key in rhs", &json!([1, 2])))?;
    let decision = engine.execute(vec![row("hit", 1), row("miss", 3)])?;
    assert_eq!(decision.matched.len(), 1);

    let engine = compiler.compile(source("r.key in r.items", &Value::Null))?;
    let facts = vec![
        Fact::new("row", "a", json!({"key":1,"items":[1,2]})),
        Fact::new("row", "b", json!({"key":1,"items":[1,20]})),
    ];
    limit(&engine.execute(facts).unwrap_err(), "value bytes");

    let nested = json!({"a":[1,2],"b":[1,20]});
    let engine = compiler.compile(source("1 in rhs.a && 1 in rhs.b", &nested))?;
    limit(&engine.execute(row("a", 1)).unwrap_err(), "value bytes");
    Ok(())
}

#[test]
fn construction_precedes_short_circuiting() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_value_depth = 1;
    let compiler = Compiler::with_limits(limits);
    let run = |condition| {
        compiler
            .compile(source(condition, &json!([1, [2]])))?
            .execute(row("a", 1))
    };

    assert_eq!(run("true || r.key in rhs")?.matched.len(), 1);
    assert_eq!(run("false && r.key in rhs")?.matched, []);
    assert_eq!(run("r.key in [1, 'bad']")?.matched.len(), 1);
    assert_eq!(run("r.key not in [1, 'bad']")?.matched, []);
    for condition in [
        "r.key in ['bad', 1]",
        "r.key in [1, 1 / 0]",
        "(1 / 0) in rhs",
    ] {
        let err = run(condition).unwrap_err();
        assert_eq!(err.code(), Code::ExpressionEvaluation);
        assert_eq!(err.location().unwrap().phase(), Phase::Match);
        assert_eq!(err.path(), Some("rules[0].when[0].where"));
    }
    limit(&run("r.key not in rhs").unwrap_err(), "value depth");
    Ok(())
}

#[test]
fn result_and_container_budgets_are_independent() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_value_bytes = 4;
    limits.run.max_args_bytes = 6;
    let compiler = Compiler::with_limits(limits);
    let run = |condition| {
        compiler
            .compile(source(condition, &json!([1])))?
            .execute(row("a", 1))
    };
    assert_eq!(run("r.key in rhs")?.matched.len(), 1);
    limit(&run("r.key not in rhs").unwrap_err(), "value bytes");
    limit(
        &run("1 in rhs && list.contains(rhs, 1)").unwrap_err(),
        "argument bytes",
    );
    limit(&run("1 in rhs && rhs in [rhs]").unwrap_err(), "value bytes");
    Ok(())
}

#[test]
fn lazy_lists_follow_each_candidate() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let mut limits = Limits::default();
    limits.run.max_calls = 2;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("wrap", 1, move |args| {
        seen.fetch_add(1, Ordering::Relaxed);
        Ok(json!([args[0]]))
    })?;
    let mut input = source(
        "r.key == 0 || (r.key in items && 0 not in items)",
        &Value::Null,
    );
    input["rules"][0]["vars"] = json!([{"name":"items","expression":"wrap(r.key)"}]);
    let engine = compiler.compile(input)?;
    let result = engine.execute(vec![row("skip", 0), row("a", 1), row("b", 2)])?;
    assert_eq!(result.matched.len(), 3);
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    Ok(())
}
