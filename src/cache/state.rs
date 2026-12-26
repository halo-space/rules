use std::hash::RandomState;
use std::sync::Arc;

use hashlink::LinkedHashMap;

use super::{Key, Plan};

#[derive(Debug, Default)]
pub(super) struct State {
    pub(super) bytes: usize,
    entries: LinkedHashMap<Key, Entry, RandomState>,
}

#[derive(Debug)]
struct Entry {
    bytes: usize,
    plan: Arc<Plan>,
}

impl State {
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn clear(&mut self) {
        self.entries.clear();
        self.bytes = 0;
    }

    pub(super) fn get(&mut self, key: &Key) -> Option<Arc<Plan>> {
        self.entries
            .to_back(key)
            .map(|entry| Arc::clone(&entry.plan))
    }

    pub(super) fn insert(
        &mut self,
        key: Key,
        plan: Arc<Plan>,
        capacity: usize,
        max_bytes: usize,
    ) -> Arc<Plan> {
        if let Some(existing) = self.get(&key) {
            return existing;
        }
        let Some(bytes) = key
            .bytes
            .checked_add(plan.payload_bytes())
            .filter(|n| *n <= max_bytes)
        else {
            return plan;
        };
        // Oldest at the front. A hit or insertion always becomes newest.
        while self.entries.len() >= capacity || self.bytes > max_bytes - bytes {
            let Some((_, oldest)) = self.entries.pop_front() else {
                return plan;
            };
            self.bytes -= oldest.bytes;
        }
        self.bytes += bytes;
        self.entries.insert(
            key,
            Entry {
                plan: Arc::clone(&plan),
                bytes,
            },
        );
        plan
    }
}
