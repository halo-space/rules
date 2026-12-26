use std::sync::Arc;

use serde_json::json;

use super::Cache;
use crate::{Compiler, Limits};

#[test]
fn canonical_key_ignores_object_order() {
    let left = json!({ "schemaVersion": "1.0", "id": "rules", "rules": [] });
    let right = json!({ "rules": [], "id": "rules", "schemaVersion": "1.0" });

    let limits = Limits::default().compile;
    assert_eq!(
        Cache::build_key(
            &crate::json::decode(left.to_string(), usize::MAX).unwrap(),
            limits
        ),
        Cache::build_key(
            &crate::json::decode(right.to_string(), usize::MAX).unwrap(),
            limits
        )
    );
}

#[test]
fn insert_or_get_returns_the_existing_plan() {
    let cache = Cache::new(1).expect("cache should be valid");
    let (key, first_candidate) = compiled_entry("shared");
    let (_, second_candidate) = compiled_entry("shared");

    let first = cache.insert_or_get(key.clone(), Arc::clone(&first_candidate));
    let second = cache.insert_or_get(key, Arc::clone(&second_candidate));

    assert!(Arc::ptr_eq(&first, &second));
    assert!(Arc::ptr_eq(&first, &first_candidate));
    assert!(!Arc::ptr_eq(&first, &second_candidate));
}

#[test]
fn host_registration_preserves_cache_order() -> Result<(), crate::Error> {
    let cache = Cache::new(2)?;
    let mut compiler = Compiler::new();
    let source = |id: &str| json!({"schemaVersion":"1.0","id":id,"rules":[]});
    let key = |id| {
        let value = crate::json::decode(source(id), usize::MAX).expect("valid cache fixture");
        Cache::build_key(&value, Limits::default().compile)
    };
    compiler.compile_cached(source("a"), &cache)?;
    compiler.compile_cached(source("b"), &cache)?;

    // Even a definition that uses no callback must leave the LRU untouched.
    compiler.register("host.ready", 0, |_| Ok(json!(true)))?;
    compiler.compile_cached(source("a"), &cache)?;
    compiler.compile_cached(source("c"), &cache)?;
    assert!(cache.get(&key("c")).is_none());

    Compiler::new().compile_cached(source("d"), &cache)?;
    assert!(cache.get(&key("a")).is_none());
    assert!(cache.get(&key("b")).is_some());
    Ok(())
}

#[test]
fn evicts_the_least_recently_used_plan() {
    let cache = Cache::new(2).expect("cache should be valid");
    let (key_a, plan_a) = compiled_entry("a");
    let (key_b, plan_b) = compiled_entry("b");
    let (key_c, plan_c) = compiled_entry("c");

    cache.insert_or_get(key_a.clone(), plan_a);
    cache.insert_or_get(key_b.clone(), plan_b);
    cache.get(&key_a);
    cache.insert_or_get(key_c.clone(), plan_c);

    assert!(cache.get(&key_a).is_some());
    assert!(cache.get(&key_b).is_none());
    assert!(cache.get(&key_c).is_some());
}

#[test]
fn recency_survives_the_old_clock_boundary() {
    // Compare against a wide timestamp oracle. The cache itself has no clock.
    let cache = Cache::new(3).expect("positive capacity");
    let entries = ["a", "b", "c", "d", "e"].map(compiled_entry);
    let mut times = [None; 5];
    let start = u128::from(u64::MAX) - 3;
    for (offset, id) in [0, 1, 2, 1, 0, 3, 3, 4, 1, 2].into_iter().enumerate() {
        let (key, plan) = &entries[id];
        if times[id].is_none() && times.iter().flatten().count() == 3 {
            let (oldest, _) = times
                .iter()
                .enumerate()
                .filter_map(|(i, t)| t.map(|t| (i, t)))
                .min_by_key(|&(_, t)| t)
                .expect("three live entries");
            times[oldest] = None;
        }
        let cached = cache.get(key);
        assert_eq!(cached.is_some(), times[id].is_some());
        if cached.is_none() {
            cache.insert_or_get(key.clone(), plan.clone());
        }
        times[id] = Some(start + offset as u128);
    }
    for ((key, _), used) in entries.iter().zip(times) {
        assert_eq!(cache.get(key).is_some(), used.is_some());
    }
}

fn compiled_entry(id: &str) -> (super::Key, Arc<crate::model::Plan>) {
    let value = json!({
        "schemaVersion": "1.0",
        "id": id,
        "rules": [{
            "id": "rule",
            "when": [{ "type": "value", "as": "value" }],
            "then": []
        }]
    });
    let limits = Limits::default();
    let key = Cache::build_key(&value, limits.compile);
    let plan = Compiler::with_limits(limits)
        .plan(value.into())
        .expect("rule should compile");
    (key, Arc::new(plan))
}

#[test]
fn byte_limit_can_require_multiple_lru_evictions() {
    let (a, first) = compiled_entry("a");
    let (b, second) = compiled_entry("b");
    let (c, third) = compiled_entry("c");
    let size = a.bytes;
    let cache = Cache::with_bytes(8, size * 3).expect("positive limits");
    cache.insert_or_get(a.clone(), first);
    cache.insert_or_get(b.clone(), second);
    cache.insert_or_get(c.clone(), third);
    cache.get(&a);
    let (large, plan) = compiled_entry(&"x".repeat(size + 1));
    cache.insert_or_get(large.clone(), plan);
    assert!(cache.get(&a).is_some());
    assert!(cache.get(&b).is_none());
    assert!(cache.get(&c).is_none());
    assert!(cache.get(&large).is_some());
    assert_eq!(cache.bytes(), size * 3);
}

mod cost;
mod release;
