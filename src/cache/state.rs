use std::borrow::Borrow;
use std::hash::RandomState;
use std::sync::Arc;

use hashlink::LinkedHashMap;

use super::{Key, Plan};

#[derive(Debug, Default)]
pub(super) struct State {
    pub(super) bytes: usize,
    entries: LinkedHashMap<Stored, Entry, RandomState>,
}

/// The map owns keys but accepts lookups with a shorter lifetime.
#[derive(Debug, PartialEq, Eq, Hash)]
struct Stored(Key<'static>);

impl<'a> Borrow<Key<'a>> for Stored {
    fn borrow(&self) -> &Key<'a> {
        &self.0
    }
}

#[derive(Debug)]
struct Entry {
    bytes: usize,
    plan: Arc<Plan>,
}

/// Keep the common single eviction or lost publication off the heap.
#[derive(Default)]
pub(super) struct Retired {
    first: Option<Arc<Plan>>,
    rest: Vec<Arc<Plan>>,
}

impl Retired {
    fn push(&mut self, plan: Arc<Plan>) {
        if self.first.is_none() {
            self.first = Some(plan);
        } else {
            self.rest.push(plan);
        }
    }
}

impl State {
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn get(&mut self, key: &Key<'_>) -> Option<Arc<Plan>> {
        self.entries
            .to_back(key)
            .map(|entry| Arc::clone(&entry.plan))
    }

    #[must_use = "release retired plans after unlocking the cache"]
    pub(super) fn insert(
        &mut self,
        key: Key<'static>,
        plan: Arc<Plan>,
        capacity: usize,
        max_bytes: usize,
    ) -> (Arc<Plan>, Retired) {
        let mut retired = Retired::default();
        if let Some(existing) = self.get(&key) {
            retired.push(plan);
            return (existing, retired);
        }
        let Some(bytes) = key
            .digest
            .bytes
            .checked_add(plan.payload_bytes())
            .filter(|n| *n <= max_bytes)
        else {
            return (plan, retired);
        };
        // Oldest at the front. A hit or insertion always becomes newest.
        while self.entries.len() >= capacity || self.bytes > max_bytes - bytes {
            let Some((_, oldest)) = self.entries.pop_front() else {
                return (plan, retired);
            };
            self.bytes -= oldest.bytes;
            retired.push(oldest.plan);
        }
        self.bytes += bytes;
        self.entries.insert(
            Stored(key),
            Entry {
                plan: Arc::clone(&plan),
                bytes,
            },
        );
        (plan, retired)
    }
}
