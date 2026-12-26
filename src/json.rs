//! Strict JSON decoding for rule and workflow definitions.

pub(crate) mod depth;
mod value;

use std::collections::HashSet;
use std::fmt::{self, Formatter};

use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::limits::resource_limit_error;
use crate::size::Budget;

/// Owned input accepted by [`decode`].
#[derive(Debug)]
pub enum Source {
    /// JSON text. Duplicate decoded keys are checked before deserialization.
    Text(String),
    /// A value supplied by a caller or another serde boundary.
    Value(Value),
}

impl From<&str> for Source {
    fn from(input: &str) -> Self {
        Self::Text(input.to_owned())
    }
}

impl From<String> for Source {
    fn from(input: String) -> Self {
        Self::Text(input)
    }
}

impl From<&String> for Source {
    fn from(input: &String) -> Self {
        Self::Text(input.clone())
    }
}

impl From<Value> for Source {
    fn from(input: Value) -> Self {
        Self::Value(input)
    }
}

/// Decodes and normalizes JSON text or an owned JSON value.
///
/// Text is checked for raw byte size and duplicate keys before decoding to a value.
/// Both input forms are sorted recursively and checked for compact byte size
/// and nesting depth.
///
/// # Errors
///
/// Returns a rules error for invalid JSON, repeated keys, excessive nesting or
/// raw or compact JSON larger than `max_bytes`.
pub fn decode(input: impl Into<Source>, max_bytes: usize) -> Result<Value, Error> {
    input.into().read("JSON bytes", max_bytes, invalid_json)
}

impl Source {
    pub(crate) fn read(
        self,
        resource: &'static str,
        max: usize,
        invalid: fn(&serde_json::Error) -> Error,
    ) -> Result<Value, Error> {
        let value = match self {
            Self::Text(text) => {
                if text.len() > max {
                    return Err(resource_limit_error(resource, max, text.len()));
                }
                parse_text(&text).map_err(|error| invalid(&error))?
            }
            Self::Value(value) => value,
        };
        value::prepare(value, Budget::new(resource, max))
    }
}

fn invalid_json(source: &serde_json::Error) -> Error {
    Error::new(Code::InvalidJson, format!("invalid JSON: {source}")).at(Phase::Compile, "$")
}

fn parse_text(input: &str) -> Result<Value, serde_json::Error> {
    // Validate before Value can discard duplicates. Let serde_json decode
    // numbers itself, including its arbitrary-precision representation.
    serde_json::from_str::<Unique>(input)?;
    serde_json::from_str(input)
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
