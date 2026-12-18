mod state;
#[cfg(test)]
mod tests;

use state::State;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use crate::error::{Code, Error};
use crate::limits::CompileLimits;
use crate::model::Plan;

#[derive(Debug, Clone)]
pub struct Cache {
    capacity: usize,
    max_bytes: usize,
    state: Arc<Mutex<State>>,
}

impl Cache {
    /// Creates a plan cache with a 64 MiB estimated byte limit.
    ///
    /// # Errors
    ///
    /// Returns an error when `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, Error> {
        Self::with_bytes(capacity, 64 * 1024 * 1024)
    }

    /// Bounds both the number of entries and their total estimated bytes.
    /// A larger plan is usable but will not be cached.
    ///
    /// # Errors
    ///
    /// Returns an error if either limit is zero.
    pub fn with_bytes(capacity: usize, max_bytes: usize) -> Result<Self, Error> {
        if capacity == 0 || max_bytes == 0 {
            return Err(Error::new(
                Code::InvalidCacheCapacity,
                "cache capacity and byte limit must be greater than zero",
            ));
        }

        Ok(Self {
            capacity,
            max_bytes,
            state: Arc::new(Mutex::new(State::default())),
        })
    }

    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Total compact definition bytes plus serialized prepared payload
    /// values. Excludes Rust allocation overhead and compiled AST storage.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.lock().bytes
    }

    #[must_use]
    pub const fn max_bytes(&self) -> usize {
        self.max_bytes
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
        // The shared definition decoder already sorts all object keys.
        let encoded = value.to_string();

        Key {
            rule_set_id,
            schema,
            bytes: encoded.len(),
            content_hash: blake3::hash(encoded.as_bytes()).into(),
            limits,
        }
    }

    pub(crate) fn get(&self, key: &Key) -> Option<Arc<Plan>> {
        self.lock().get(key)
    }

    pub(crate) fn insert_or_get(&self, key: Key, plan: Arc<Plan>) -> Arc<Plan> {
        self.lock().insert(key, plan, self.capacity, self.max_bytes)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    rule_set_id: String,
    schema: String,
    content_hash: [u8; 32],
    bytes: usize,
    limits: CompileLimits,
}
