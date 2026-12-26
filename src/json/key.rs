use std::fmt;

use serde::de::{self, Deserialize, Deserializer, Visitor};

/// `serde_json` can present a high-precision numeric token as a synthetic map.
/// A real map key honors the newtype request, even when the name is escaped.
/// The synthetic key instead visits its marker directly as a string.
pub(super) enum Key {
    Field(String),
    Number,
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_newtype_struct("Key", Name)
    }
}

struct Name;

impl<'de> Visitor<'de> for Name {
    type Value = Key;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON member name")
    }

    fn visit_newtype_struct<D: Deserializer<'de>>(self, input: D) -> Result<Key, D::Error> {
        String::deserialize(input).map(Key::Field)
    }

    fn visit_str<E: de::Error>(self, name: &str) -> Result<Key, E> {
        match name {
            "$serde_json::private::Number" => Ok(Key::Number),
            _ => Err(E::custom("unexpected JSON marker")),
        }
    }
}
