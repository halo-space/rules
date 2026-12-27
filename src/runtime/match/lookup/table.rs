//! Keep one representative and ordered handles per exact composite key.
use std::hash::{BuildHasher, Hasher, RandomState};

use hashbrown::HashTable;

use super::shape::{Shape, Source};
use super::{Bounds, Fact, FactHandle, Lookup};

pub(super) struct Table<'a> {
    shape: Shape<'a>,
    seed: RandomState,
    buckets: HashTable<Bucket<'a>>,
}

struct Bucket<'a> {
    hash: u64,
    sample: &'a Fact,
    handles: Vec<FactHandle>,
}

impl<'a> Table<'a> {
    pub(super) fn new(
        fields: &'a [Lookup],
        fact: &'a Fact,
        handle: FactHandle,
        bounds: Bounds,
    ) -> Option<Self> {
        let seed = RandomState::new();
        let mut hash = seed.build_hasher();
        let shape = Shape::new(fields, fact, bounds, &mut hash)?;
        let mut table = Self {
            shape,
            seed,
            buckets: HashTable::new(),
        };
        table.push(hash.finish(), fact, handle);
        Some(table)
    }

    pub(super) fn fields(&self) -> &[Lookup] {
        self.shape.fields
    }

    pub(super) fn insert(&mut self, fact: &'a Fact, handle: FactHandle) -> Option<()> {
        let hash = self
            .shape
            .hash(Source::Candidate(fact), self.seed.build_hasher())?;
        self.push(hash, fact, handle);
        Some(())
    }

    fn push(&mut self, hash: u64, fact: &'a Fact, handle: FactHandle) {
        let same = |bucket: &Bucket<'_>| {
            bucket.hash == hash && self.shape.matches(bucket.sample, Source::Candidate(fact))
        };
        let entry = self
            .buckets
            .entry(hash, same, |bucket| bucket.hash)
            .or_insert_with(|| Bucket {
                hash,
                sample: fact,
                handles: Vec::new(),
            });
        entry.into_mut().handles.push(handle);
    }

    pub(super) fn find(&self, facts: &[&Fact]) -> Option<&[FactHandle]> {
        let source = Source::Prefix(facts);
        let hash = self.shape.hash(source, self.seed.build_hasher())?;
        Some(self.select(hash, source))
    }

    fn select(&self, hash: u64, source: Source<'_>) -> &[FactHandle] {
        let bucket = self.buckets.find(hash, |bucket| {
            bucket.hash == hash && self.shape.matches(bucket.sample, source)
        });
        bucket
            .map(|bucket| bucket.handles.as_slice())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
