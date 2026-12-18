use std::thread;

use rules::{Cache, Engine, Fact, Limits, error::Code};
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

    Engine::from_json_cached(RULES, &cache).expect("first engine should compile");
    Engine::from_json_cached(REORDERED_RULES, &cache).expect("second engine should use cache");

    assert_eq!(cache.capacity(), 4);
    assert_eq!(cache.len(), 1);
    assert!(!cache.is_empty());
}

#[test]
fn scope_limits_participate_in_cache_identity() {
    let cache = Cache::new(4).expect("cache should be valid");
    Engine::from_json_cached_with_limits(
        RULES,
        &cache,
        Limits {
            max_payloads: 1,
            ..Limits::default()
        },
    )
    .expect("first engine should compile");
    Engine::from_json_cached_with_limits(
        RULES,
        &cache,
        Limits {
            max_payloads: 2,
            ..Limits::default()
        },
    )
    .expect("second engine should compile under a different limit");

    assert_eq!(cache.len(), 2);
}

#[test]
fn cached_engines_keep_execution_state_isolated() {
    let cache = Cache::new(1).expect("cache should be valid");
    let first = Engine::from_json_cached(RULES, &cache).expect("engine should compile");
    let second = Engine::from_json_cached(RULES, &cache).expect("engine should use cache");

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
fn failed_compilation_is_not_cached() {
    let cache = Cache::new(2).expect("cache should be valid");
    let invalid = RULES.replace("value.amount > 0", "unknown.amount > 0");

    for _ in 0..2 {
        let error = Engine::from_json_cached(&invalid, &cache)
            .expect_err("invalid rule should fail every time");
        assert_eq!(error.code(), &Code::UnknownPatternReference);
    }

    assert_eq!(cache.len(), 0);
}

#[test]
fn invalid_json_is_not_cached() {
    let cache = Cache::new(2).expect("cache should be valid");

    for _ in 0..2 {
        let error =
            Engine::from_json_cached("{", &cache).expect_err("invalid JSON should fail every time");
        assert_eq!(error.code(), &Code::InvalidJson);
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
                Engine::from_json_cached(RULES, &cache).expect("engine should load")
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

    assert_eq!(error.code(), &Code::InvalidCacheCapacity);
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
        Engine::from_json_cached(format!("  {source}  "), &cache)?;
        assert_eq!(cache.bytes(), size);
    }
    let large = source.replace("value", "larger");
    let engine = Engine::from_json_cached(&large, &cache)?;
    assert_eq!(engine.execute(vec![])?.id, "larger");
    assert_eq!(cache.bytes(), size);
    assert_eq!(cache.len(), 1);

    let small = Cache::with_bytes(3, size - 1)?;
    Engine::from_json_cached(&source, &small)?;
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
                    Engine::from_json_cached(&value, &cache).expect("valid definition");
                    assert!(cache.bytes() <= cache.max_bytes());
                }
            });
        }
    });
    assert_eq!(cache.len(), 3);
    assert_eq!(cache.bytes(), cache.max_bytes());
    Ok(())
}
