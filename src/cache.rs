mod digest;
mod key;
mod state;
#[cfg(test)]
mod tests;

use key::Key;
use state::State;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;

use crate::Error;
use crate::error::Code;
use crate::json::Document;
use crate::limits::Compile;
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

    /// Removes all cached plans and resets the estimated byte count.
    ///
    /// Existing [`Engine`](crate::Engine) values keep their immutable plan and
    /// remain executable after the cache is cleared. Other callers can
    /// repopulate the cache while this call releases the detached plans.
    pub fn clear(&self) {
        let mut old = State::default();
        std::mem::swap(&mut *self.lock(), &mut old);
    }

    /// Compile on a miss without holding the cache lock. A concurrent
    /// publisher may win while the plan is being compiled.
    pub(crate) fn resolve(
        &self,
        document: Document,
        limits: Compile,
        compile: impl FnOnce(Value) -> Result<Plan, Error>,
    ) -> Result<Arc<Plan>, Error> {
        let (value, digest) = digest::encode(document)?;
        let key = Key::new(&value, digest, limits);
        if let Some(plan) = self.get(&key) {
            return Ok(plan);
        }
        let key = key.into_owned();
        let plan = Arc::new(compile(value)?);
        Ok(self.insert_or_get(key, plan))
    }

    fn get(&self, key: &Key<'_>) -> Option<Arc<Plan>> {
        self.lock().get(key)
    }

    fn insert_or_get(&self, key: Key<'static>, plan: Arc<Plan>) -> Arc<Plan> {
        // End the guard's lifetime before releasing any last plan references.
        let (selected, retired) = self.lock().insert(key, plan, self.capacity, self.max_bytes);
        drop(retired);
        selected
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
