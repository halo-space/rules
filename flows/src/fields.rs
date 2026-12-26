use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt;

use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// Read metadata and variables directly into their ordered maps.
pub(super) fn read<'de, D: Deserializer<'de>>(
    input: D,
) -> Result<BTreeMap<String, Value>, D::Error> {
    input.deserialize_map(Fields)
}

#[derive(Deserialize)]
#[serde(transparent)]
struct Item(#[serde(deserialize_with = "rules::json::field")] Value);

struct Fields;

impl<'de> Visitor<'de> for Fields {
    type Value = BTreeMap<String, Value>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON object with unique field names")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut input: A) -> Result<Self::Value, A::Error> {
        let mut fields = BTreeMap::new();
        while let Some(name) = input.next_key::<String>()? {
            match fields.entry(name) {
                Entry::Vacant(entry) => {
                    let Item(value) = input.next_value()?;
                    entry.insert(value);
                }
                Entry::Occupied(entry) => {
                    return Err(A::Error::custom(format!(
                        "duplicate JSON object key `{}`",
                        entry.key()
                    )));
                }
            }
        }
        Ok(fields)
    }
}
