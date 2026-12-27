use std::borrow::Cow;
use std::cell::{Cell, OnceCell};

use serde_json::Value;

// After the inline result, scan at most seven more sources. Small rules
// already fit in a short direct table.
const SPARSE: usize = 7;

/// Results may be borrowed while more sources complete. Keep each result at
/// its original address until the candidate changes.
#[derive(Debug, Default)]
pub(super) struct Values<'a> {
    first: OnceCell<(usize, Cow<'a, Value>)>,
    sparse: OnceCell<Box<[Entry<'a>]>>,
    dense: OnceCell<Box<[Entry<'a>]>>,
    // Number of writes after the first, across both tables.
    used: Cell<usize>,
}

/// Source indices are recorded in write order in both tables. Values are
/// stored in write order in the small table and by source in the dense one.
#[derive(Debug, Default)]
struct Entry<'a> {
    value: OnceCell<Cow<'a, Value>>,
    source: Cell<usize>,
}

impl<'a> Values<'a> {
    #[inline]
    pub(super) fn get(&self, index: usize) -> Option<&Cow<'a, Value>> {
        let (first, value) = self.first.get()?;
        if index == *first {
            return Some(value);
        }
        if let Some(dense) = self.dense.get()
            && let Some(stored) = dense[index].value.get()
        {
            return Some(stored);
        }
        self.sparse
            .get()?
            .iter()
            .take(self.used.get())
            .find(|entry| entry.source.get() == index)?
            .value
            .get()
    }

    /// Called only for an absent source whose value passed the retention check.
    #[inline]
    pub(super) fn insert(&self, index: usize, value: Cow<'a, Value>, count: usize) -> &Value {
        if self.first.get().is_none() {
            return &self.first.get_or_init(|| (index, value)).1;
        }
        let pos = self.used.get();
        let entry = if count > SPARSE + 1 && pos < SPARSE {
            let entries = self.sparse.get_or_init(|| allocate(SPARSE));
            entries[pos].source.set(index);
            &entries[pos]
        } else {
            let entries = self.dense.get_or_init(|| allocate(count));
            entries[pos].source.set(index);
            &entries[index]
        };
        self.used.set(pos + 1);
        entry.value.get_or_init(|| value)
    }

    pub(super) fn clear(&mut self) -> bool {
        if self.first.take().is_none() {
            return false;
        }
        let used = self.used.take();
        let mut start = 0;
        if let Some(sparse) = self.sparse.get_mut() {
            start = used.min(SPARSE);
            sparse[..start].fill_with(Entry::default);
        }
        if let Some(dense) = self.dense.get_mut() {
            if used + 1 == dense.len() {
                dense.fill_with(Entry::default);
            } else {
                // A value and an unrelated write index can share one entry.
                for pos in start..used {
                    let index = dense[pos].source.get();
                    dense[index].value = OnceCell::new();
                }
            }
        }
        true
    }
}

fn allocate<'a>(count: usize) -> Box<[Entry<'a>]> {
    (0..count).map(|_| Entry::default()).collect()
}

#[cfg(test)]
mod tests;
