use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::*;
use rules::{Cache, Engine, Limits};

#[test]
fn dynamic_cache_cannot_suppress_checked_errors() -> Result<(), Error> {
    let cache = Cache::new(1)?;
    let dynamic = Compiler::new();
    let value = source("is_missing(o.hlod)");
    let plan = dynamic.compile_cached(value.to_string(), &cache)?;
    assert_eq!(plan.execute(order())?.stats.hits, 1);
    assert_eq!(cache.len(), 1);
    let checked = compiler();
    let error = checked.validate(value.clone()).unwrap_err();
    assert_eq!(
        checked.compile_cached(value.clone(), &cache).unwrap_err(),
        error
    );
    let other = checked
        .clone()
        .with_fields("order", [("hlod", Type::Bool.optional())]);
    other.compile_cached(value, &cache)?;
    assert_eq!(
        checked
            .compile_cached(source("true"), &cache)?
            .execute(order())?
            .stats
            .hits,
        1
    );
    assert_eq!(cache.len(), 1);
    let empty = Cache::new(1)?;
    checked.compile_cached(source("true"), &empty)?;
    assert!(empty.is_empty());
    Ok(())
}

#[test]
fn omitted_and_unlisted_fields_preserve_dynamic_evaluation() -> Result<(), Error> {
    for expr in [
        "is_missing(o.hlod)",
        "true || o.amount == 'bad'",
        "o.name > 2",
        "o.extra.label",
    ] {
        let value = source(expr);
        let original = Engine::build(value.clone())?;
        let unlisted = Compiler::new()
            .with_fields("buyer", Fields::default())
            .compile(value)?;
        assert_eq!(original.inspect(), unlisted.inspect());
        assert_eq!(original.execute(order()), unlisted.execute(order()));
    }
    let engine = compiler().compile(source("o.amount > 0"))?;
    let bad = Fact::new("order", "a", json!({"amount":"bad"}));
    engine.check(&bad)?;
    assert_eq!(
        engine.execute(bad).unwrap_err().code(),
        Code::ExpressionEvaluation
    );
    Ok(())
}

#[test]
fn host_results_stay_dynamic_and_checks_do_not_call_functions() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut compiler = compiler();
    compiler.register("host.copy", 1, move |args| {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(args[0].clone())
    })?;
    let mut value = source("host.copy(o.amount) > rate && (true || host.copy(o.name))");
    value["payloads"] = json!([{"name":"rate","expression":"host.copy(2)"}]);
    let engine = compiler.compile(value)?;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(engine.execute(order())?.stats.hits, 1);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    rejected(
        &compiler,
        &source("host.copy(o.hlod)"),
        Code::UnknownExpressionReference,
        "rules[0].when[0].where",
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    Ok(())
}

#[test]
fn normal_validation_and_limits_still_precede_field_checks() {
    let mut limits = Limits::default();
    limits.compile.max_expression_nodes = 1;
    let compiler = Compiler::with_limits(limits).with_fields("order", Fields::default());
    let error = compiler.compile(source("o.hlod == true")).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    let bad = source("absent.x");
    assert_eq!(
        compiler.validate(bad.clone()).unwrap_err(),
        Engine::build(bad).unwrap_err()
    );
}
