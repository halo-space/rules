use std::collections::BTreeMap;
use std::collections::btree_map::{Entry, VacantEntry};
use std::fmt;

use serde::de::{DeserializeSeed, Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::FactRef;

pub(super) fn read<'de, D: Deserializer<'de>>(
    input: D,
) -> Result<BTreeMap<String, FactRef>, D::Error> {
    input.deserialize_map(Bindings)
}

struct Bindings;

impl<'de> Visitor<'de> for Bindings {
    type Value = BTreeMap<String, FactRef>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a map")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut input: A) -> Result<Self::Value, A::Error> {
        let mut bindings = BTreeMap::new();
        while let Some(entry) = input.next_key_seed(Name(&mut bindings))? {
            entry.insert(input.next_value()?);
        }
        Ok(bindings)
    }
}

/// Check inside the key callback so path trackers retain the repeated name.
struct Name<'a>(&'a mut BTreeMap<String, FactRef>);

impl<'a, 'de> DeserializeSeed<'de> for Name<'a> {
    type Value = VacantEntry<'a, String, FactRef>;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Self::Value, D::Error> {
        match self.0.entry(String::deserialize(input)?) {
            Entry::Vacant(entry) => Ok(entry),
            Entry::Occupied(entry) => Err(D::Error::custom(format_args!(
                "duplicate JSON object key `{}` in bindings",
                entry.key()
            ))),
        }
    }
}
