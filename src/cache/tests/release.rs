use std::sync::{Arc, Mutex, OnceLock, Weak};

use serde_json::{Value, json};

use super::{Cache, compiled_entry};
use crate::cache::{Key, Plan, State};
use crate::{Compiler, Limits};

type Observed = Arc<OnceLock<(usize, usize)>>;

struct Probe {
    cache: Weak<Mutex<State>>,
    observed: Observed,
}

impl Drop for Probe {
    fn drop(&mut self) {
        if let Some(cache) = self.cache.upgrade()
            && let Ok(state) = cache.try_lock()
        {
            let _ = self.observed.set((state.len(), state.bytes));
        }
    }
}

fn source(id: &str) -> Value {
    json!({"schemaVersion":"1.0","id":id,"rules":[{
        "id":"probe","when":[{"type":"row","as":"r","where":"host.ready()"}],"then":[]
    }]})
}

// The public compiler bypasses caching for callbacks. Private publication lets
// a test attach a destructor to the plan without instrumenting the runtime.
fn watched(cache: &Cache, id: &str) -> (Key<'static>, Arc<Plan>, Observed) {
    let observed = Observed::default();
    let probe = Probe {
        cache: Arc::downgrade(&cache.state),
        observed: observed.clone(),
    };
    let mut compiler = Compiler::new();
    compiler
        .register("host.ready", 0, move |_| {
            let _keep = &probe;
            Ok(json!(true))
        })
        .expect("valid test function");
    let value = source(id);
    let key = super::key(value.clone());
    let plan = compiler.plan(value.into()).expect("valid test definition");
    (key, Arc::new(plan), observed)
}

#[test]
fn clear_releases_after_reset() {
    let cache = Cache::new(2).expect("positive capacity");
    let (key, plan, released) = watched(&cache, "old");
    cache.insert_or_get(key, plan);
    assert!(released.get().is_none());

    cache.clone().clear();
    assert_eq!(released.get(), Some(&(0, 0)));
    let (key, next) = compiled_entry("next");
    let size = key.digest.bytes;
    cache.insert_or_get(key, next);
    assert_eq!(cache.bytes(), size);
}

#[test]
fn capacity_releases_after_publication() {
    let cache = Cache::new(1).expect("positive capacity");
    let (key, plan, released) = watched(&cache, "old");
    cache.insert_or_get(key, plan);
    let (key, next) = compiled_entry("new");
    let size = key.digest.bytes;
    cache.insert_or_get(key, next);
    assert_eq!(released.get(), Some(&(1, size)));
}

#[test]
fn eviction_preserves_an_engine_until_its_last_owner_drops() {
    let cache = Cache::new(1).expect("positive capacity");
    let (key, plan, released) = watched(&cache, "old");
    let old = crate::Engine::from_plan(cache.insert_or_get(key, plan), Limits::default().run);
    let (key, next) = compiled_entry("new");
    let size = key.digest.bytes;
    cache.insert_or_get(key, next);

    assert!(released.get().is_none());
    assert_eq!(cache.bytes(), size);
    let result = old
        .execute(crate::Fact::new("row", "1", json!({})))
        .expect("old engine still works");
    assert_eq!(result.matched.len(), 1);
    drop(old);
    assert_eq!(released.get(), Some(&(1, size)));
}

#[test]
fn both_victims_see_the_final_lru_charge() {
    let size = source("a").to_string().len();
    let cache = Cache::with_bytes(4, 3 * size).expect("positive limits");
    let (a, first, retained) = watched(&cache, "a");
    let (b, second, removed_b) = watched(&cache, "b");
    let (c, third, removed_c) = watched(&cache, "c");
    cache.insert_or_get(a.clone(), first);
    cache.insert_or_get(b.clone(), second);
    cache.insert_or_get(c.clone(), third);
    cache.get(&a);
    let (big, plan, _) = watched(&cache, &"x".repeat(size + 1));
    cache.insert_or_get(big.clone(), plan);

    assert_eq!(removed_b.get(), Some(&(2, 3 * size)));
    assert_eq!(removed_c.get(), Some(&(2, 3 * size)));
    assert!(retained.get().is_none());
    assert!(cache.get(&a).is_some() && cache.get(&big).is_some());
    assert!(cache.get(&b).is_none() && cache.get(&c).is_none());
}

#[test]
fn losing_candidate_releases_after_refreshing_the_winner() {
    let cache = Cache::new(2).expect("positive capacity");
    let (key, first, _) = watched(&cache, "a");
    let (other, second) = compiled_entry("b");
    let bytes = key.digest.bytes + other.digest.bytes;
    let winner = cache.insert_or_get(key.clone(), first);
    cache.insert_or_get(other.clone(), second);

    let (same, duplicate, released) = watched(&cache, "a");
    let chosen = cache.insert_or_get(same, duplicate);
    assert!(Arc::ptr_eq(&winner, &chosen));
    assert_eq!(released.get(), Some(&(2, bytes)));
    let (new, third) = compiled_entry("c");
    cache.insert_or_get(new, third);
    assert!(cache.get(&key).is_some());
    assert!(cache.get(&other).is_none());
}
