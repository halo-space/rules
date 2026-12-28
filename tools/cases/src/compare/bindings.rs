//! Map observer pairs to declaration slots once per row. Identity and report
//! order always use the binding names, independent of the storage layout.
mod indices;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use serde::{Serialize, Serializer};

use indices::Indices;

pub(super) struct Layout<'a> {
    slots: HashMap<&'a str, usize>,
    sorted: Vec<(&'a str, usize)>,
}

impl<'a> Layout<'a> {
    pub fn new(names: impl Iterator<Item = &'a str>) -> Self {
        let mut sorted: Vec<_> = names.zip(0..).collect();
        let slots = sorted.iter().copied().collect();
        sorted.sort_unstable_by_key(|&(name, _)| name);
        Self { slots, sorted }
    }
}

pub(super) struct Batch {
    remaining: usize,
    indices: Vec<usize>,
}

impl Batch {
    pub fn new() -> Self {
        Self {
            remaining: 1_000_000,
            indices: Vec::new(),
        }
    }

    pub fn capture<'a, 'b>(
        &mut self,
        layout: &'a Layout<'a>,
        pairs: impl Iterator<Item = (&'b str, usize)>,
        previous: Option<&Bindings<'_>>,
    ) -> Result<Bindings<'a>, &'static str> {
        let width = layout.sorted.len();
        self.remaining = self
            .remaining
            .checked_sub(width)
            .ok_or("comparison exceeds 1000000 binding entries per batch")?;

        // A fact index is always below usize::MAX. Clear every slot so that
        // even an incomplete observer row cannot inherit a previous value.
        self.indices.clear();
        self.indices.resize(width, usize::MAX);
        let mut count = 0;
        for (name, index) in pairs {
            let &slot = layout.slots.get(name).ok_or("unknown binding name")?;
            if self.indices[slot] != usize::MAX {
                return Err("duplicate binding name");
            }
            self.indices[slot] = index;
            count += 1;
        }
        if count != width {
            return Err("incomplete binding row");
        }
        // A shared layout permits storage reuse only. Cross-version identity
        // always compares full name/index pairs below.
        let values = Indices::new(
            &self.indices,
            previous
                .filter(|row| std::ptr::eq(row.layout, layout))
                .map(|row| &row.values),
        );
        Ok(Bindings { layout, values })
    }
}

pub(super) struct Bindings<'a> {
    layout: &'a Layout<'a>,
    values: Indices,
}

impl Bindings<'_> {
    fn pairs(&self) -> impl ExactSizeIterator<Item = (&str, usize)> {
        let (prefix, suffix) = self.values.parts();
        self.layout.sorted.iter().map(move |&(name, slot)| {
            let index = if slot < prefix.len() {
                prefix[slot]
            } else {
                suffix[slot - prefix.len()]
            };
            (name, index)
        })
    }
}

impl PartialEq for Bindings<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.pairs().eq(other.pairs())
    }
}

impl Eq for Bindings<'_> {}

impl Hash for Bindings<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.layout.sorted.len().hash(state);
        for pair in self.pairs() {
            pair.hash(state);
        }
    }
}

impl Serialize for Bindings<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.pairs())
    }
}
