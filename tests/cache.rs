use std::thread;

use rules::{Cache, Compiler, Fact, Limits, error::Code};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "cache_rules",
  "rules": [
    {
      "id": "positive_value",
      "when": [
        {
          "type": "value",
          "as": "value",
          "where": "value.amount > 0"
        }
      ],
      "then": []
    }
  ]
}
"#;

const REORDERED_RULES: &str = r#"
{
  "rules": [
    {
      "then": [],
      "when": [
        {
          "where": "value.amount > 0",
          "as": "value",
          "type": "value"
        }
      ],
      "id": "positive_value"
    }
  ],
  "id": "cache_rules",
  "schemaVersion": "1.0"
}
"#;

#[test]
fn cached_construction_reuses_canonical_json_entry() {
    let cache = Cache::new(4).expect("cache should be valid");

    Compiler::new()
        .compile_cached(RULES, &cache)
        .expect("first engine should compile");
    Compiler::new()
        .compile_cached(REORDERED_RULES, &cache)
        .expect("second engine should use cache");

    assert_eq!(cache.capacity(), 4);
    assert_eq!(cache.len(), 1);
    assert!(!cache.is_empty());
}

#[test]
fn cached_construction_accepts_a_structured_value() {
    let cache = Cache::new(4).expect("cache should be valid");
    let value: serde_json::Value = serde_json::from_str(RULES).expect("valid rule json");

    Compiler::new()
        .compile_cached(value, &cache)
        .expect("structured engine should compile");
    Compiler::new()
        .compile_cached(RULES, &cache)
        .expect("text engine should use the same cache entry");

    assert_eq!(cache.len(), 1);
}

#[test]
fn scope_limits_participate_in_cache_identity() {
    let cache = Cache::new(4).expect("cache should be valid");
    let mut limits = Limits::default();
    limits.compile.max_payloads = 1;
    Compiler::with_limits(limits)
        .compile_cached(RULES, &cache)
        .expect("first engine should compile");
    let mut limits = Limits::default();
    limits.compile.max_payloads = 2;
    Compiler::with_limits(limits)
        .compile_cached(RULES, &cache)
        .expect("second engine should compile under a different limit");

    assert_eq!(cache.len(), 2);
}

#[test]
fn cached_engines_keep_execution_state_isolated() {
    let cache = Cache::new(1).expect("cache should be valid");
    let first = Compiler::new()
        .compile_cached(RULES, &cache)
        .expect("engine should compile");
    let second = Compiler::new()
        .compile_cached(RULES, &cache)
        .expect("engine should use cache");

    let matching = first
        .execute(Fact::new("value", "value-1", json!({ "amount": 1 })))
        .expect("execution should work");
    let not_matching = second
        .execute(Fact::new("value", "value-2", json!({ "amount": 0 })))
        .expect("execution should work");

    assert_eq!(matching.matched.len(), 1);
    assert_eq!(not_matching.matched.len(), 0);
    assert_eq!(matching.facts[0].id, "value-1");
    assert_eq!(not_matching.facts[0].id, "value-2");
}

#[test]
fn clearing_cache_keeps_existing_engine_executable() -> Result<(), rules::Error> {
    let cache = Cache::new(2)?;
    let engine = Compiler::new().compile_cached(RULES, &cache)?;
    assert_eq!(cache.len(), 1);
    assert!(cache.bytes() > 0);

    cache.clear();

    assert!(cache.is_empty());
    assert_eq!(cache.bytes(), 0);
    let decision = engine.execute(Fact::new("value", "value-1", json!({ "amount": 1 })))?;
    assert_eq!(decision.matched.len(), 1);
    Ok(())
}

#[test]
fn failed_compilation_is_not_cached() {
    let cache = Cache::new(2).expect("cache should be valid");
    let invalid = RULES.replace("value.amount > 0", "unknown.amount > 0");

    for _ in 0..2 {
        let error = Compiler::new()
            .compile_cached(&invalid, &cache)
            .expect_err("invalid rule should fail every time");
        assert_eq!(error.code(), Code::UnknownPatternReference);
    }

    assert_eq!(cache.len(), 0);
}

#[test]
fn invalid_json_is_not_cached() {
    let cache = Cache::new(2).expect("cache should be valid");

    for _ in 0..2 {
        let error = Compiler::new()
            .compile_cached("{", &cache)
            .expect_err("invalid JSON should fail every time");
        assert_eq!(error.code(), Code::InvalidJson);
    }

    assert_eq!(cache.len(), 0);
}

#[test]
fn concurrent_loads_share_one_cache_entry() {
    let cache = Cache::new(4).expect("cache should be valid");
    let handles = (0..8)
        .map(|_| {
            let cache = cache.clone();
            thread::spawn(move || {
                Compiler::new()
                    .compile_cached(RULES, &cache)
                    .expect("engine should load")
            })
        })
        .collect::<Vec<_>>();

    for handle in handles {
        handle.join().expect("loader thread should finish");
    }

    assert_eq!(cache.len(), 1);
}

#[test]
fn zero_capacity_is_rejected() {
    let error = Cache::new(0).expect_err("zero capacity should fail");

    assert_eq!(error.code(), Code::InvalidCacheCapacity);
}

#[test]
fn estimated_bytes_include_prepared_values_and_skip_large_entries() -> Result<(), rules::Error> {
    let source = json!({"schemaVersion":"1.0","id":"value","rules":[],
        "payloads":[{"name":"x","expression":"[1,2]"}]})
    .to_string();
    let size = source.len() + "[1,2]".len();
    assert!(Cache::with_bytes(1, 0).is_err());
    let cache = Cache::with_bytes(4, size)?;
    for _ in 0..2 {
        Compiler::new().compile_cached(format!("  {source}  "), &cache)?;
        assert_eq!(cache.bytes(), size);
    }
    let large = source.replace("value", "larger");
    let engine = Compiler::new().compile_cached(&large, &cache)?;
    assert_eq!(engine.execute(vec![])?.id, "larger");
    assert_eq!(cache.bytes(), size);
    assert_eq!(cache.len(), 1);

    let small = Cache::with_bytes(3, size - 1)?;
    Compiler::new().compile_cached(&source, &small)?;
    assert_eq!(small.bytes(), 0);
    assert!(small.is_empty());
    Ok(())
}

#[test]
fn concurrent_writes_charge_each_key_once() -> Result<(), rules::Error> {
    let source = json!({"schemaVersion":"1.0","id":"0","rules":[]}).to_string();
    let cache = Cache::with_bytes(5, source.len() * 3)?;
    thread::scope(|scope| {
        for i in 0..8 {
            let value = source.replace("\"0\"", &format!("\"{}\"", i % 4));
            let cache = cache.clone();
            scope.spawn(move || {
                for _ in 0..20 {
                    Compiler::new()
                        .compile_cached(&value, &cache)
                        .expect("valid definition");
                    assert!(cache.bytes() <= cache.max_bytes());
                }
            });
        }
    });
    assert_eq!(cache.len(), 3);
    assert_eq!(cache.bytes(), cache.max_bytes());
    Ok(())
}

#[test]
fn argument_limits_are_separate_on_cache_hits() -> Result<(), rules::Error> {
    let cache = Cache::new(2)?;
    let input = json!({"schemaVersion":"1.0","id":"args",
        "payloads":[{"name":"size","expression":"list.length([1,2])"}],
        "rules":[{"id":"r","when":[{"type":"value","as":"v","where":"list.length(v.items) == size"}],"then":[]}]
    });
    let mut limits = Limits::default();
    limits.compile.max_args_bytes = 7;
    limits.run.max_args_bytes = 7;
    let build = |limits| Compiler::with_limits(limits).compile_cached(input.clone(), &cache);
    let item = || Fact::new("value", "a", json!({"items":[1,2]}));
    assert_eq!(build(limits)?.execute(item())?.matched.len(), 1);

    limits.run.max_args_bytes = 6;
    let warm = build(limits)?;
    let error = warm.execute(item()).expect_err("runtime argument limit");
    assert_eq!(error.location().expect("limit").path(), "argument bytes");
    assert_eq!(error.path(), Some("rules[0].when[0].where"));
    assert_eq!(cache.len(), 1);

    limits.compile.max_args_bytes = 6;
    limits.run.max_args_bytes = 7;
    let error = build(limits).expect_err("static argument limit");
    assert_eq!(error.path(), Some("payloads[0].expression"));
    assert_eq!(cache.len(), 1);
    Ok(())
}
