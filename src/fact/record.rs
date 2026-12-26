use std::fmt;

use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use super::Shape;
use crate::Fact;
use crate::json::{Data, depth};

#[derive(Clone, Copy, Deserialize)]
#[serde(field_identifier, rename_all = "lowercase")]
enum Field {
    Type,
    Id,
    Data,
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Self::Type => "type",
            Self::Id => "id",
            Self::Data => "data",
        }
    }
}

/// Both readers require the same fields. Only the engine checks identity
/// and the shape of business data, including a present null.
fn record(mut take: impl FnMut(Field) -> Option<Value>) -> Result<Fact, Shape> {
    let mut text = |field: Field| {
        let mut value = take(field).ok_or(Shape::Missing(field.name()))?;
        if let Value::String(text) = value {
            return Ok(text);
        }
        depth::release(&mut value);
        Err(Shape::Text(field.name()))
    };
    let kind = text(Field::Type)?;
    let id = text(Field::Id)?;
    let data = take(Field::Data).ok_or(Shape::Missing(Field::Data.name()))?;
    Ok(Fact::new(kind, id, data))
}

impl TryFrom<Value> for Fact {
    type Error = Shape;

    fn try_from(mut value: Value) -> Result<Self, Self::Error> {
        let result = owned(&mut value);
        if result.is_err() {
            // Unread fields may contain unchecked, deeply nested JSON.
            depth::release(&mut value);
        }
        result
    }
}

fn owned(value: &mut Value) -> Result<Fact, Shape> {
    let fields = value.as_object_mut().ok_or(Shape::Object)?;
    let fact = record(|field| fields.remove(field.name()))?;
    if let Some(name) = fields.keys().min() {
        return Err(Shape::Extra(name.clone()));
    }
    Ok(fact)
}

impl<'de> Deserialize<'de> for Fact {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_map(Fields::default())
    }
}

#[derive(Default)]
struct Fields {
    kind: Option<Value>,
    id: Option<Value>,
    data: Option<Value>,
}

impl Fields {
    fn slot(&mut self, field: Field) -> &mut Option<Value> {
        match field {
            Field::Type => &mut self.kind,
            Field::Id => &mut self.id,
            Field::Data => &mut self.data,
        }
    }
}

impl<'de> Visitor<'de> for Fields {
    type Value = Fact;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a Fact object")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut input: A) -> Result<Fact, A::Error> {
        while let Some(field) = input.next_key()? {
            let slot = self.slot(field);
            if slot.is_some() {
                return Err(A::Error::duplicate_field(field.name()));
            }
            // Typed reads preserve the original Serde field path and input position.
            *slot = Some(match field {
                Field::Type | Field::Id => Value::String(input.next_value()?),
                Field::Data => input.next_value::<Data>()?.0,
            });
        }
        record(|field| self.slot(field).take()).map_err(|error| match error {
            Shape::Missing(name) => A::Error::missing_field(name),
            other => A::Error::custom(other),
        })
    }
}
