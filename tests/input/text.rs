use rules::{
    Cache, Compiler, Limits,
    error::{Code, Phase},
    json::decode,
};

use super::rejected;

fn compiler(max: usize) -> Compiler {
    let mut limits = Limits::default();
    limits.compile.max_rule_bytes = max;
    Compiler::with_limits(limits)
}

#[test]
fn utf8_and_whitespace_count_before_a_warm_cache_hit() {
    let text = String::from(
        r#"{"id":"orders","schemaVersion":"1.0","metadata":{"label":"订单📦"},"rules":[]}"#,
    );
    let max = text.len();
    let compiler = compiler(max);
    let cache = Cache::new(1).unwrap();
    compiler.validate(&text).unwrap();
    let engine = compiler.compile_cached(text.as_str(), &cache).unwrap();
    let bytes = cache.bytes();

    let padded = format!("{text}\n");
    assert!(padded.chars().count() < max);
    let error = compiler.validate(&padded).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), None);
    let location = error.location().unwrap();
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), "rule bytes");
    assert!(error.message().ends_with(&format!("attempted {}", max + 1)));
    assert_eq!(compiler.compile(padded.as_str()).unwrap_err(), error);
    assert_eq!(compiler.compile_cached(&padded, &cache).unwrap_err(), error);
    assert_eq!(compiler.compile_cached(padded, &cache).unwrap_err(), error);
    assert_eq!((cache.len(), cache.bytes()), (1, bytes));
    let cached = compiler.compile_cached(text, &cache).unwrap();
    assert_eq!(cached.inspect(), engine.inspect());
}

#[test]
fn raw_limit_precedes_syntax_and_duplicate_diagnostics() {
    for (input, code, path) in [
        (
            r#"{"title":"例","t\u0069tle":0}"#,
            Code::InvalidSchema,
            "title",
        ),
        (r#"{"title":"例","x":}"#, Code::InvalidJson, "$"),
    ] {
        let text = input.to_owned();
        let max = text.len() - 1;
        let error = rejected(&compiler(max), &text);
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.location().unwrap().path(), "rule bytes");
        assert_eq!(compiler(max).validate(text.clone()).unwrap_err(), error);
        let json = decode(&text, max).unwrap_err();
        assert_eq!(json.code(), Code::ResourceLimitExceeded);
        assert_eq!(json.location().unwrap().path(), "JSON bytes");
        assert_eq!(json.path(), None);

        let at_limit = compiler(text.len());
        let error = rejected(&at_limit, &text);
        assert_eq!(error.code(), code);
        assert_eq!(error.location().unwrap().phase(), Phase::Compile);
        assert_eq!(error.info().path(), Some(path));
        assert_eq!(at_limit.validate(text).unwrap_err(), error);
    }
}
