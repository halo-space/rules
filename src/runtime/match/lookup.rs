use std::collections::HashMap;

use serde_json::Value;

use super::{Row, budget::Budget};
use crate::expression::Bounds;
use crate::model::compiled::Lookup;
use crate::runtime::memory::{FactHandle, Memory};
use crate::{Error, Fact};

mod key;
mod probe;
mod shape;
mod table;
use key::{Key, Kind};
use probe::Probe;
use table::Table;

pub(super) struct Index<'a> {
    memory: &'a Memory,
    bounds: Bounds,
    state: State<'a>,
}

enum State<'a> {
    Empty,
    Single {
        field: &'a Lookup,
        kind: Kind,
        buckets: HashMap<Key<'a>, Vec<FactHandle>>,
    },
    Composite {
        table: Table<'a>,
        probe: Probe<'a>,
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
            memory,
            bounds,
            state: State::Empty,
        };
        let Some((&first, rest)) = candidates.split_first() else {
            return Ok(Some(index));
        };
        // Excluding a candidate skips a false equality. It must fit too.
        if bounds.check(&Value::Bool(false)).is_err() {
            return Ok(None);
        }
        budget.visit_candidate()?;
        let Some(state) = memory
            .fact(first)
            .and_then(|fact| State::first(fields, fact, first, bounds))
        else {
            return Ok(None);
        };
        index.state = state;
        for &handle in rest {
            budget.visit_candidate()?;
            let Some(fact) = memory.fact(handle) else {
                return Ok(None);
            };
            if index.state.insert(fact, handle, bounds).is_none() {
                return Ok(None);
            }
        }
        Ok(Some(index))
    }

    /// None requests the ordered scan. An empty slice is a proven miss.
    pub(super) fn candidates(&mut self, prefix: &Row<'a>) -> Option<&[FactHandle]> {
        match &mut self.state {
            State::Empty => Some(&[]),
            State::Single {
                field,
                kind,
                buckets,
            } => {
                let fact = self.memory.fact(prefix.get(&field.binding)?)?;
                let key = Key::read(fact, &field.previous, self.bounds)?;
                if key.kind() != *kind {
                    return None;
                }
                Some(buckets.get(&key).map(Vec::as_slice).unwrap_or_default())
            }
            State::Composite { table, probe } => {
                let facts = probe.bind(prefix, table.fields(), self.memory)?;
                table.find(facts)
            }
        }
    }
}

impl<'a> State<'a> {
    fn first(
        fields: &'a [Lookup],
        fact: &'a Fact,
        handle: FactHandle,
        bounds: Bounds,
    ) -> Option<Self> {
        if let [field] = fields {
            let key = Key::read(fact, &field.current, bounds)?;
            return Some(Self::Single {
                field,
                kind: key.kind(),
                buckets: HashMap::from([(key, vec![handle])]),
            });
        }
        Some(Self::Composite {
            table: Table::new(fields, fact, handle, bounds)?,
            probe: Probe::default(),
        })
    }

    fn insert(&mut self, fact: &'a Fact, handle: FactHandle, bounds: Bounds) -> Option<()> {
        match self {
            Self::Empty => None,
            Self::Single {
                field,
                kind,
                buckets,
            } => {
                let key = Key::read(fact, &field.current, bounds)?;
                if key.kind() != *kind {
                    return None;
                }
                buckets.entry(key).or_default().push(handle);
                Some(())
            }
            Self::Composite { table, .. } => table.insert(fact, handle),
        }
    }
}
