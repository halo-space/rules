use std::fmt;

use serde::de::{self, Deserialize, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value, map::Entry};

use super::key::Key;
use crate::error::Path;

/// Keep the parser error intact so its category and original position survive.
pub(super) fn parse(text: &str) -> Result<Value, (serde_json::Error, String)> {
    let mut input = serde_json::Deserializer::from_str(text);
    let mut path = String::new();
    let reader = Reader {
        path: &Path::Root,
        duplicate: Some(&mut path),
    };
    let result = reader.deserialize(&mut input).and_then(|value| {
        input.end()?;
        Ok(value)
    });
    result.map_err(|error| {
        if path.is_empty() {
            path.push('$');
        }
        (error, path)
    })
}

/// Serde adapter for a JSON field inside a runtime record.
///
/// Use `#[serde(deserialize_with = "rules::json::field")]` on a
/// [`Value`] to preserve literal keys and high-precision JSON numbers.
/// For bounded document decoding and key normalization use [`super::decode`].
///
/// # Errors
///
/// Returns the deserializer error for invalid data or duplicate object keys.
pub fn field<'de, D: Deserializer<'de>>(input: D) -> Result<Value, D::Error> {
    input.deserialize_any(Reader {
        path: &Path::Root,
        duplicate: None,
    })
}

/// Keep the business keys open while requiring an object at the root.
pub(crate) fn object<'de, D: Deserializer<'de>>(input: D) -> Result<Value, D::Error> {
    let Data(value) = super::record::read(input)?;
    if value.is_object() {
        Ok(value)
    } else {
        Err(de::Error::custom("expected a JSON object"))
    }
}

/// Untyped data read from JSON text or a normalized definition.
#[derive(Debug)]
pub(crate) struct Data(pub(crate) Value);

impl<'de> Deserialize<'de> for Data {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        field(input).map(Self)
    }
}

struct Reader<'a> {
    path: &'a Path<'a>,
    duplicate: Option<&'a mut String>,
}

impl Reader<'_> {
    fn child<'a>(&'a mut self, path: &'a Path<'a>) -> Reader<'a> {
        Reader {
            path,
            duplicate: self.duplicate.as_deref_mut(),
        }
    }
}

impl<'de> DeserializeSeed<'de> for Reader<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Value, D::Error> {
        input.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Reader<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value without duplicate object keys")
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_i128<E: de::Error>(self, value: i128) -> Result<Value, E> {
        Number::from_i128(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("integer out of range"))
    }

    fn visit_u128<E: de::Error>(self, value: u128) -> Result<Value, E> {
        Number::from_u128(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("integer out of range"))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("non-finite JSON number"))
    }

    fn visit_seq<A: SeqAccess<'de>>(mut self, mut input: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(value) =
            input.next_element_seed(self.child(&Path::Index(self.path, items.len())))?
        {
            items.push(value);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut input: A) -> Result<Value, A::Error> {
        let mut fields = Map::new();
        while let Some(key) = input.next_key()? {
            let name = match key {
                Key::Field(name) => name,
                Key::Number => {
                    let token = input.next_value::<String>()?;
                    return token.parse().map(Value::Number).map_err(de::Error::custom);
                }
            };
            match fields.entry(name) {
                Entry::Vacant(entry) => {
                    let path = Path::Key(self.path, entry.key());
                    let value = input.next_value_seed(self.child(&path))?;
                    entry.insert(value);
                }
                Entry::Occupied(entry) => {
                    if let Some(duplicate) = self.duplicate {
                        *duplicate = Path::Key(self.path, entry.key()).to_string();
                    }
                    return Err(de::Error::custom(format!(
                        "duplicate JSON object key `{}`",
                        entry.key()
                    )));
                }
            }
        }
        Ok(Value::Object(fields))
    }
}
