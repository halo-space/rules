mod aliases;
mod arrays;
mod calls;
mod join;
mod list;
mod pending;
mod phases;

use rules::{Cache, Compiler, Engine, Error, Fact, error::Code, error::Phase};
use serde_json::{Value, json};

fn order() -> Fact {
    Fact::new("order", "a", json!({"amount":42}))
}

fn source(condition: &str) -> String {
    json!({"schemaVersion":"1.0","id":"orders","rules":[
        {"id":"check","when":[{"type":"order","as":"o","where":condition}],"then":[]}
    ]})
    .to_string()
}

#[test]
fn registration_rejects_invalid_names_and_keeps_existing_functions() -> Result<(), Error> {
    let mut compiler = Compiler::new();
    for name in [
        "",
        ".bad",
        "a.",
        "a..b",
        "true",
        "a.not",
        "foo bar",
        "bad-name",
        "0a",
        "string.lower",
        "exists",
    ] {
        let error = compiler
            .register(name, 1, |_| Ok(Value::Null))
            .expect_err("invalid name");
        assert_eq!(error.code(), Code::InvalidSchema);
    }
    compiler.register("app.allowed", 0, |_| Ok(json!(true)))?;
    let error = compiler
        .register("app.allowed", 2, |_| Ok(json!(false)))
        .expect_err("duplicate name");
    assert_eq!(error.code(), Code::InvalidSchema);
    let engine = compiler.compile(source("app.allowed()"))?;
    assert_eq!(engine.execute(order())?.matched.len(), 1);
    for expression in [
        "unknown()",
        "app.allowed(1)",
        "app?.allowed()",
        "app['allowed']()",
    ] {
        let input = source(expression);
        let error = compiler.validate(&input).expect_err("invalid function");
        assert_eq!(error.code(), Code::ExpressionParse);
        assert_eq!(error.rule_id(), Some("check"));
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
        assert_eq!(
            error,
            compiler.compile(&input).expect_err("same definition")
        );
    }
    Ok(())
}

#[test]
fn engine_owns_its_bindings_without_leaking_into_the_cache() -> Result<(), Error> {
    let input = source("allowed(o.amount)");
    let cache = Cache::new(1)?;
    let make = |threshold| -> Result<Engine, Error> {
        let mut compiler = Compiler::new();
        compiler.register("allowed", 1, move |args| {
            let amount = args[0].as_i64().ok_or("expected integer")?;
            Ok(json!(amount >= threshold))
        })?;
        compiler.compile_cached(&input, &cache)
    };
    let a = make(10)?;
    let b = make(50)?;
    assert_eq!(a.execute(order())?.matched.len(), 1);
    assert_eq!(b.execute(order())?.matched.len(), 0);
    assert!(cache.is_empty());
    let error = Compiler::new()
        .compile_cached(input, &cache)
        .expect_err("not a built-in function");
    assert_eq!(error.code(), Code::ExpressionParse);
    assert!(cache.is_empty());
    Ok(())
}

#[test]
fn callback_failures_keep_the_source_and_function_name() -> Result<(), Error> {
    let mut compiler = Compiler::new();
    compiler.register("app.fail", 0, |_| Err("bad input".to_owned()))?;
    let engine = compiler.compile(source("app.fail()"))?;
    let error = engine.execute(order()).expect_err("callback failed");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert!(error.message().contains("app.fail"));
    assert!(error.message().contains("bad input"));
    assert_eq!(error.rule_id(), Some("check"));
    assert_eq!(error.path(), Some("rules[0].when[0].where"));
    let input = json!({"schemaVersion":"1.0","id":"vars","rules":[{
        "id":"bad","vars":[{"name":"v","expression":"app.fail()"}],
        "when":[{"type":"order","as":"o","where":"v"}],"then":[]
    }]});
    let error = compiler
        .compile(input.to_string())?
        .explain(order())
        .expect_err("failed var")
        .error;
    assert_eq!(error.path(), Some("rules[0].vars[0].expression"));
    let input = json!({"schemaVersion":"1.0","id":"static","rules":[],
        "payloads":[{"name":"v","expression":"app.fail()"}]});
    let error = compiler
        .validate(input.to_string())
        .expect_err("failed payload");
    assert_eq!(error.path(), Some("payloads[0].expression"));
    assert_eq!(
        error.location().expect("compile error").phase(),
        Phase::Compile
    );
    Ok(())
}
