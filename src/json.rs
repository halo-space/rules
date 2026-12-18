//! Strict JSON decoding for rule and workflow definitions.

mod value;

pub use value::normalize;
pub(crate) use value::prepare;

use std::collections::HashSet;
use std::fmt::{self, Formatter};

use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// Parses JSON, rejects duplicate decoded keys and sorts objects recursively.
/// Arrays retain their input order.
///
/// # Errors
///
/// Returns a JSON error for invalid syntax or repeated decoded keys.
pub fn parse(input: &str) -> Result<Value, serde_json::Error> {
    // Validate before Value can discard duplicates. Let serde_json decode
    // numbers itself, including its arbitrary-precision representation.
    serde_json::from_str::<Unique>(input)?;
    let mut value: Value = serde_json::from_str(input)?;
    value.sort_all_objects();
    Ok(value)
}

struct Unique;

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(Reader)
    }
}

struct Reader;

impl<'de> Visitor<'de> for Reader {
    type Value = Unique;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value without duplicate object keys")
    }

    fn visit_bool<E>(self, _: bool) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_str<E>(self, _: &str) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_unit<E>(self) -> Result<Unique, E> {
        Ok(Unique)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Unique, A::Error> {
        while sequence.next_element::<Unique>()?.is_some() {}
        Ok(Unique)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<Unique, A::Error> {
        let mut keys = HashSet::new();
        while let Some(key) = object.next_key::<String>()? {
            if keys.contains(&key) {
                return Err(de::Error::custom(format!(
                    "duplicate JSON object key `{key}`"
                )));
            }
            keys.insert(key);
            object.next_value::<Unique>()?;
        }
        Ok(Unique)
    }
}
