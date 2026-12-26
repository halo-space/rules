use std::collections::HashMap;

use serde_json::Value;

use super::{Row, budget::Budget};
use crate::Error;
use crate::expression::Bounds;
use crate::model::compiled::Lookup;
use crate::runtime::memory::{FactHandle, Memory};

mod key;
mod probe;
use key::{Key, Kind};
use probe::Probe;

pub(super) struct Index<'a> {
    fields: &'a [Lookup],
    memory: &'a Memory,
    bounds: Bounds,
    state: State<'a>,
    probe: Probe<'a>,
}

enum State<'a> {
    Empty,
    Ready {
        shape: Parts<Kind>,
        buckets: HashMap<Parts<Key<'a>>, Vec<FactHandle>>,
    },
}

impl<'a> Index<'a> {
    pub(super) fn build(
        fields: &'a [Lookup],
        candidates: &[FactHandle],
        memory: &'a Memory,
        bounds: Bounds,
        budget: &mut Budget,
    ) -> Result<Option<Self>, Error> {
        if fields.is_empty() {
            return Ok(None);
        }
        let mut index = Self {
            fields,
            memory,
            bounds,
            state: State::Empty,
            probe: Probe::new(),
        };
        let Some((&first, rest)) = candidates.split_first() else {
            return Ok(Some(index));
        };
        // Excluding a candidate skips a false equality. It must fit too.
        if bounds.check(&Value::Bool(false)).is_err() {
            return Ok(None);
        }
        budget.visit_candidate()?;
        let Some(key) = index.candidate(first) else {
            return Ok(None);
        };
        let shape = key.shape();
        let mut buckets: HashMap<_, Vec<_>> = HashMap::new();
        buckets.entry(key).or_default().push(first);

        for &handle in rest {
            budget.visit_candidate()?;
            let Some(key) = index.candidate(handle) else {
                return Ok(None);
            };
            if !key.matches(&shape) {
                return Ok(None);
            }
            buckets.entry(key).or_default().push(handle);
        }
        index.state = State::Ready { shape, buckets };
        Ok(Some(index))
    }

    fn candidate(&self, handle: FactHandle) -> Option<Parts<Key<'a>>> {
        let fact = self.memory.fact(handle)?;
        Parts::read(self.fields, |field| {
            Key::read(fact, &field.current, self.bounds)
        })
    }

    /// None requests the ordered scan. An empty slice is a proven miss.
    pub(super) fn candidates(&mut self, prefix: &Row<'a>) -> Option<&[FactHandle]> {
        match &self.state {
            State::Empty => Some(&[]),
            State::Ready { shape, buckets } => {
                let key = self
                    .probe
                    .read(prefix, self.fields, self.memory, self.bounds)?;
                if !key.matches(shape) {
                    return None;
                }
                Some(buckets.get(key).map(Vec::as_slice).unwrap_or_default())
            }
        }
    }
}

/// Keep the common single-field key and its shape inline.
#[derive(Debug, PartialEq, Eq, Hash)]
enum Parts<T> {
    One(T),
    Many(Vec<T>),
}

impl<'a> Parts<Key<'a>> {
    fn read(fields: &[Lookup], mut read: impl FnMut(&Lookup) -> Option<Key<'a>>) -> Option<Self> {
        match fields {
            [] => None,
            [field] => read(field).map(Self::One),
            _ => fields
                .iter()
                .map(read)
                .collect::<Option<Vec<_>>>()
                .map(Self::Many),
        }
    }

    fn shape(&self) -> Parts<Kind> {
        match self {
            Self::One(key) => Parts::One(key.kind()),
            Self::Many(keys) => Parts::Many(keys.iter().map(Key::kind).collect()),
        }
    }

    fn matches(&self, shape: &Parts<Kind>) -> bool {
        match (self, shape) {
            (Self::One(key), Parts::One(kind)) => key.kind() == *kind,
            (Self::Many(keys), Parts::Many(kinds)) => {
                keys.len() == kinds.len()
                    && keys
                        .iter()
                        .zip(kinds)
                        .all(|(key, kind)| key.kind() == *kind)
            }
            (Self::One(_), Parts::Many(_)) | (Self::Many(_), Parts::One(_)) => false,
        }
    }
}
