use rules::{
    Cache, Compiler, Fact, Limits,
    error::{Code, Phase},
};
use serde_json::{Value, json};

use super::{rejected, rule};

#[test]
fn compact_bytes_are_checked_before_cache_and_static_calls() {
    let text = r#"{"schemaVersion":"1.0","id":"bytes","metadata":{"n":1e10},"rules":[]}"#;
    let value: Value = serde_json::from_str(text).unwrap();
    let bytes = value.to_string().len();
    assert!(bytes > text.len());
    let compiler = |max| {
        let mut limits = Limits::default();
        limits.compile.max_rule_bytes = max;
        Compiler::with_limits(limits)
    };
    let cache = Cache::new(1).unwrap();
    for max in [bytes, bytes + 1] {
        compiler(max).compile_cached(text, &cache).unwrap();
        compiler(max).validate(value.clone()).unwrap();
    }
    let short = compiler(bytes - 1);
    let error = rejected(&short, text);
    assert_eq!(error, short.compile(value).unwrap_err());
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    let location = error.location().unwrap();
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), "rule bytes");
    assert_eq!(short.compile_cached(text, &cache).unwrap_err(), error);
    assert_eq!(cache.len(), 1);
    let with_call = text.replace(
        r#""rules":[]"#,
        r#""rules":[],"payloads":[{"name":"x","expression":"touch()"}]"#,
    );
    let mut guarded = compiler(with_call.len());
    guarded
        .register("touch", 0, |_| panic!("input must be rejected first"))
        .unwrap();
    assert_eq!(
        guarded.compile(with_call).unwrap_err().code(),
        Code::ResourceLimitExceeded
    );
}

#[test]
fn fact_bytes_include_escapes_and_input_framing() {
    for length in [0, 1, 17, 256] {
        let data = json!({"name":"💡\"\n\\".repeat(length)});
        let size = data.to_string().len();
        let facts = vec![
            Fact::new("item", "first", json!({})),
            Fact::new("item", "last\n", data),
        ];
        let total = serde_json::to_vec(&facts).unwrap().len();
        let build = |fact, input| {
            let mut limits = Limits::default();
            limits.run.max_fact_bytes = fact;
            limits.run.max_input_bytes = input;
            Compiler::with_limits(limits).compile(rule("true")).unwrap()
        };
        for (fact, input, resource, path) in [
            (size - 1, total - 1, "fact bytes", "facts[1].data"),
            (size, total - 1, "input bytes", "facts[1]"),
        ] {
            let engine = build(fact, input);
            let error = engine.check(facts.clone()).unwrap_err();
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.location().unwrap().path(), resource);
            assert_eq!(error.path(), Some(path));
            assert_eq!(engine.execute(facts.clone()).unwrap_err(), error);
            engine.execute(facts[0].clone()).unwrap();
        }
        for extra in 0..=1 {
            let engine = build(size + extra, total + extra);
            engine.check(facts.clone()).unwrap();
            assert_eq!(engine.execute(facts.clone()).unwrap().matched.len(), 2);
        }
    }
}

#[test]
fn parser_depth_includes_redundant_groups() {
    for depth in [1, 4, 16, 64] {
        let condition = |n| format!("{}true{}", "(".repeat(n), ")".repeat(n));
        let mut limits = Limits::default();
        limits.compile.max_expression_depth = depth;
        let compiler = Compiler::with_limits(limits);
        compiler.validate(rule(&condition(depth))).unwrap();
        let error = rejected(&compiler, &rule(&condition(depth + 1)).to_string());
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(
            error.location().unwrap().path(),
            "expression parser nesting"
        );
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
    }
}

#[test]
fn value_depth_is_charged_only_when_read() {
    for depth in [1, 4, 16, 64] {
        let mut limits = Limits::default();
        limits.run.max_value_depth = depth;
        let engine = Compiler::with_limits(limits)
            .compile(rule("list.length(i.x) == 1"))
            .unwrap();
        let item = |n| {
            let value = (0..n).fold(Value::Null, |v, _| Value::Array(vec![v]));
            Fact::new("item", "1", json!({"x":value}))
        };
        engine.check(item(depth + 1)).unwrap();
        let error = engine.execute(item(depth + 1)).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.location().unwrap().path(), "value depth");
        assert_eq!(error.path(), Some("rules[0].when[0]"));
        assert_eq!(engine.execute(item(depth)).unwrap().matched.len(), 1);
    }
}
