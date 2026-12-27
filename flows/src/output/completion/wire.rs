use std::fmt;

use serde::de::{DeserializeSeed, Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::Completion;
use crate::{Message, Route};

// Read Message directly. Buffering a tagged enum as untyped Serde content
// would conflate literal number-marker keys and high-precision numbers.
impl<'de> Deserialize<'de> for Completion {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_map(Record::default())
    }
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "camelCase")]
enum Field {
    Type,
    Node,
    Route,
    Message,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "camelCase")]
enum Kind {
    Complete,
    Unhandled,
}

#[derive(Default)]
struct Record {
    kind: Option<Kind>,
    node: Option<String>,
    route: Option<Route>,
    message: Option<Message>,
}

impl<'de> Visitor<'de> for Record {
    type Value = Completion;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a completion object")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<Completion, A::Error> {
        while let Some(field) = map.next_key_seed(&self)? {
            match field {
                Field::Type => self.kind = Some(map.next_value_seed(Tag(self.route.as_ref()))?),
                Field::Node => self.node = Some(map.next_value()?),
                Field::Route => self.route = Some(map.next_value()?),
                Field::Message => self.message = Some(map.next_value()?),
            }
        }

        let kind = self.kind.ok_or_else(|| A::Error::missing_field("type"))?;
        let node = self.node.ok_or_else(|| A::Error::missing_field("node"))?;
        let message = self
            .message
            .ok_or_else(|| A::Error::missing_field("message"))?;
        match kind {
            Kind::Complete => Ok(Completion::Complete { node, message }),
            Kind::Unhandled => Ok(Completion::Unhandled {
                node,
                route: self.route.ok_or_else(|| A::Error::missing_field("route"))?,
                message,
            }),
        }
    }
}

// Reject duplicates and forbidden keys while the reader still tracks the key.
impl<'de> DeserializeSeed<'de> for &Record {
    type Value = Field;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Field, D::Error> {
        let field = Field::deserialize(input)?;
        let repeated = match field {
            Field::Type if self.kind.is_some() => "type",
            Field::Node if self.node.is_some() => "node",
            Field::Message if self.message.is_some() => "message",
            Field::Route if self.route.is_some() => "route",
            Field::Route if matches!(self.kind, Some(Kind::Complete)) => {
                return Err(D::Error::unknown_field(
                    "route",
                    &["type", "node", "message"],
                ));
            }
            _ => return Ok(field),
        };
        Err(D::Error::duplicate_field(repeated))
    }
}

// A route may precede the tag. In that order the tag reveals the conflict.
struct Tag<'a>(Option<&'a Route>);

impl<'de> DeserializeSeed<'de> for Tag<'_> {
    type Value = Kind;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Kind, D::Error> {
        let kind = Kind::deserialize(input)?;
        if self.0.is_some() && matches!(kind, Kind::Complete) {
            return Err(D::Error::custom("complete cannot include route"));
        }
        Ok(kind)
    }
}
