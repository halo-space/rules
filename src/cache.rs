use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Map, Value};

use crate::error::{Error, ErrorCode};
use crate::limits::CompileLimits;
use crate::model::Plan;

#[derive(Debug, Clone)]
pub struct Cache {
    capacity: usize,
    state: Arc<Mutex<State>>,
}

impl Cache {
    /// Creates a bounded in-memory Plan cache.
    ///
    /// # Errors
    ///
    /// Returns an error when `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, Error> {
        if capacity == 0 {
            return Err(Error::new(
                ErrorCode::InvalidCacheCapacity,
                "cache capacity must be greater than zero",
            ));
        }

        Ok(Self {
            capacity,
            state: Arc::new(Mutex::new(State::default())),
        })
    }

    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.lock().entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(crate) fn build_key(value: &Value, limits: CompileLimits) -> Key {
        let rule_set_id = value
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let schema = value
            .get("schemaVersion")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let canonical = canonicalize(value);
        let encoded = canonical.to_string();

        Key {
            rule_set_id,
            schema,
            content_hash: blake3::hash(encoded.as_bytes()).into(),
            limits,
        }
    }

    pub(crate) fn get(&self, key: &Key) -> Option<Arc<Plan>> {
        let mut state = self.lock();
        let used_at = state.tick();
        let entry = state.entries.get_mut(key)?;
        entry.used_at = used_at;
        Some(Arc::clone(&entry.plan))
    }

    pub(crate) fn insert_or_get(&self, key: Key, plan: Arc<Plan>) -> Arc<Plan> {
        let mut state = self.lock();
        let used_at = state.tick();

        if let Some(entry) = state.entries.get_mut(&key) {
            entry.used_at = used_at;
            return Arc::clone(&entry.plan);
        }

        if state.entries.len() == self.capacity
            && let Some(oldest) = state
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.used_at)
                .map(|(key, _)| key.clone())
        {
            state.entries.remove(&oldest);
        }

        state.entries.insert(
            key,
            Entry {
                plan: Arc::clone(&plan),
                used_at,
            },
        );
        plan
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Debug, Default)]
struct State {
    entries: HashMap<Key, Entry>,
    clock: u64,
}

impl State {
    fn tick(&mut self) -> u64 {
        if self.clock == u64::MAX {
            self.rebase();
        }
        self.clock = self.clock.saturating_add(1);
        self.clock
    }

    fn rebase(&mut self) {
        let mut order = self
            .entries
            .iter()
            .map(|(key, entry)| (key.clone(), entry.used_at))
            .collect::<Vec<_>>();
        order.sort_unstable_by(|left, right| {
            left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0))
        });

        self.clock = 0;
        for (index, (key, _)) in order.into_iter().enumerate() {
            let used_at = (index as u64).saturating_add(1);
            if let Some(entry) = self.entries.get_mut(&key) {
                entry.used_at = used_at;
            }
            self.clock = used_at;
        }
    }
}

#[derive(Debug)]
struct Entry {
    plan: Arc<Plan>,
    used_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Key {
    rule_set_id: String,
    schema: String,
    content_hash: [u8; 32],
    limits: CompileLimits,
}

fn canonicalize(value: &Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.iter().map(canonicalize).collect()),
        Value::Object(values) => {
            let mut fields = values.iter().collect::<Vec<_>>();
            fields.sort_unstable_by_key(|(key, _)| *key);
            Value::Object(
                fields
                    .into_iter()
                    .map(|(key, value)| (key.clone(), canonicalize(value)))
                    .collect::<Map<_, _>>(),
            )
        }
        value => value.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::Cache;
    use crate::{Limits, compiler};

    #[test]
    fn canonical_key_ignores_object_order() {
        let left = json!({ "schemaVersion": "1.0", "id": "rules", "rules": [] });
        let right = json!({ "rules": [], "id": "rules", "schemaVersion": "1.0" });

        let limits = Limits::default().compilation();
        assert_eq!(
            Cache::build_key(&left, limits),
            Cache::build_key(&right, limits)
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
    fn clock_rebase_preserves_lru_and_tie_order() {
        let cache = Cache::new(2).expect("cache should be valid");
        let (key_a, plan_a) = compiled_entry("a");
        let (key_b, plan_b) = compiled_entry("b");
        let (key_c, plan_c) = compiled_entry("c");

        cache.insert_or_get(key_a.clone(), plan_a);
        cache.insert_or_get(key_b.clone(), plan_b);
        {
            let mut state = cache.state.lock().expect("cache state should be available");
            state.clock = u64::MAX;
            state
                .entries
                .get_mut(&key_a)
                .expect("first entry should exist")
                .used_at = u64::MAX;
            state
                .entries
                .get_mut(&key_b)
                .expect("second entry should exist")
                .used_at = u64::MAX;
        }

        cache.insert_or_get(key_c.clone(), plan_c);

        assert!(cache.get(&key_a).is_none());
        assert!(cache.get(&key_b).is_some());
        assert!(cache.get(&key_c).is_some());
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
        let key = Cache::build_key(&value, limits.compilation());
        let plan = compiler::from_value(value, &crate::Compiler::with_limits(limits))
            .expect("rule should compile");
        (key, Arc::new(plan))
    }
}
