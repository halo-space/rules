//! One component per equality, one hash contribution per candidate path.
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use super::{Bounds, Fact, Key, Kind, Lookup};

pub(super) struct Shape<'a> {
    pub(super) fields: &'a [Lookup],
    columns: Vec<Column>,
    bounds: Bounds,
}

struct Column {
    kind: Kind,
    first: bool,
}

#[derive(Clone, Copy)]
pub(super) enum Source<'a> {
    Candidate(&'a Fact),
    Prefix(&'a [&'a Fact]),
}

impl<'a> Source<'a> {
    fn read(self, i: usize, field: &Lookup, bounds: Bounds) -> Option<Key<'a>> {
        match self {
            Self::Candidate(fact) => Key::read(fact, &field.current, bounds),
            Self::Prefix(facts) => Key::read(facts.get(i)?, &field.previous, bounds),
        }
    }
}

impl<'a> Shape<'a> {
    pub(super) fn new(
        fields: &'a [Lookup],
        first: &Fact,
        bounds: Bounds,
        hash: &mut impl Hasher,
    ) -> Option<Self> {
        let mut seen = HashMap::new();
        let mut columns = Vec::with_capacity(fields.len());
        for field in fields {
            let path = field.current.as_slice();
            if let Some(&kind) = seen.get(path) {
                columns.push(Column { kind, first: false });
            } else {
                let key = Key::read(first, path, bounds)?;
                key.hash(hash);
                seen.insert(path, key.kind());
                columns.push(Column {
                    kind: key.kind(),
                    first: true,
                });
            }
        }
        Some(Self {
            fields,
            columns,
            bounds,
        })
    }

    // A repeated candidate path is already safe. Every previous operand
    // still needs its own check, even for a prefix that cannot match.
    fn parts(&self, source: Source<'_>) -> impl Iterator<Item = (usize, &Lookup, &Column)> {
        let candidate = matches!(source, Source::Candidate(_));
        self.fields
            .iter()
            .zip(&self.columns)
            .enumerate()
            .filter(move |(_, (_, column))| column.first || !candidate)
            .map(|(i, (field, column))| (i, field, column))
    }

    pub(super) fn hash(&self, source: Source<'_>, mut hash: impl Hasher) -> Option<u64> {
        for (i, field, column) in self.parts(source) {
            let key = source.read(i, field, self.bounds)?;
            if key.kind() != column.kind {
                return None;
            }
            if column.first {
                key.hash(&mut hash);
            }
        }
        Some(hash.finish())
    }

    // The bucket representative and source have passed admission and
    // cannot change before this matching stage ends.
    pub(super) fn matches(&self, sample: &Fact, source: Source<'_>) -> bool {
        self.parts(source).all(|(i, field, _)| {
            Key::read(sample, &field.current, self.bounds)
                .is_some_and(|key| Some(key) == source.read(i, field, self.bounds))
        })
    }
}
