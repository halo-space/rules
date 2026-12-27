use std::collections::BTreeMap;

use serde::{Serialize, Serializer};

use super::{Memory, resolve};
use crate::runtime::hit::Hit;
use crate::{Error, Fact, FactRef};

#[derive(Serialize)]
struct Identity<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    id: &'a str,
}

type Entry<'a> = (&'a str, &'a Fact);

/// The public map uses key order. Keep the common single binding on the stack.
pub(in crate::runtime) enum Refs<'a> {
    One(Entry<'a>),
    Many(Vec<Entry<'a>>),
}

impl<'a> Refs<'a> {
    pub(in crate::runtime) fn new(hit: &Hit<'a>, memory: &'a Memory) -> Result<Self, Error> {
        let rule_id = hit.rule.id.as_ref();
        let entry = |name: &'a str, handle| {
            let fact =
                resolve(memory, name, handle).map_err(|error| error.with_rule_id(rule_id))?;
            Ok::<_, Error>((name, fact))
        };
        let count = hit.bindings.len();
        if count == 1
            && let Some((name, handle)) = hit.bindings.iter().next()
        {
            return Ok(Self::One(entry(name, handle)?));
        }
        let mut entries = Vec::with_capacity(count);
        for (name, handle) in hit.bindings.iter() {
            entries.push(entry(name, handle)?);
        }
        entries.sort_unstable_by_key(|&(name, _)| name);
        Ok(Self::Many(entries))
    }

    fn entries(&self) -> &[Entry<'_>] {
        match self {
            Self::One(entry) => std::slice::from_ref(entry),
            Self::Many(entries) => entries,
        }
    }
}

impl Serialize for Refs<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.entries().iter().map(|&(name, fact)| {
            (
                name,
                Identity {
                    kind: &fact.fact_type,
                    id: &fact.id,
                },
            )
        }))
    }
}

impl From<Refs<'_>> for BTreeMap<String, FactRef> {
    fn from(refs: Refs<'_>) -> Self {
        let own = |(name, fact): Entry<'_>| {
            (
                name.to_owned(),
                FactRef {
                    fact_type: fact.fact_type.clone(),
                    id: fact.id.clone(),
                },
            )
        };
        match refs {
            Refs::One(entry) => Self::from([own(entry)]),
            Refs::Many(entries) => entries.into_iter().map(own).collect(),
        }
    }
}

#[cfg(test)]
mod cost;
