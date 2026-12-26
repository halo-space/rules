use std::fmt;

use serde::de::value::{MapAccessDeserializer, SeqAccessDeserializer};
use serde::de::{Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::{Message, Route};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Completion {
    Complete {
        node: String,
        message: Message,
    },
    Unhandled {
        node: String,
        route: Route,
        message: Message,
    },
}

impl Completion {
    #[must_use]
    pub fn node(&self) -> &str {
        match self {
            Self::Complete { node, .. } | Self::Unhandled { node, .. } => node,
        }
    }

    #[must_use]
    pub const fn message(&self) -> &Message {
        match self {
            Self::Complete { message, .. } | Self::Unhandled { message, .. } => message,
        }
    }
}

// An internally tagged derive buffers the message as untyped Serde content.
// Read it directly so real numbers and literal number keys remain distinct.
impl<'de> Deserialize<'de> for Completion {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(Record)
    }
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "camelCase")]
enum Kind {
    Complete,
    Unhandled,
}

fn route<'de, D: Deserializer<'de>>(input: D) -> Result<Option<Value>, D::Error> {
    rules::json::field(input).map(Some)
}

struct Record;

impl<'de> Visitor<'de> for Record {
    type Value = Completion;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a tagged completion")
    }

    fn visit_map<A: MapAccess<'de>>(self, input: A) -> Result<Completion, A::Error> {
        #[derive(Deserialize)]
        struct Fields {
            #[serde(rename = "type")]
            kind: Kind,
            node: String,
            message: Message,
            // Only unhandled completions interpret the route.
            #[serde(default, deserialize_with = "route")]
            route: Option<Value>,
        }

        let Fields {
            kind,
            node,
            message,
            route,
        } = Fields::deserialize(MapAccessDeserializer::new(input))?;
        match kind {
            Kind::Complete => Ok(Completion::Complete { node, message }),
            Kind::Unhandled => {
                let route = route.ok_or_else(|| A::Error::missing_field("route"))?;
                let route = Route::deserialize(route).map_err(A::Error::custom)?;
                Ok(Completion::Unhandled {
                    node,
                    route,
                    message,
                })
            }
        }
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut input: A) -> Result<Completion, A::Error> {
        let kind = input
            .next_element()?
            .ok_or_else(|| A::Error::missing_field("type"))?;
        let fields = SeqAccessDeserializer::new(input);
        match kind {
            Kind::Complete => {
                let (node, message) = Deserialize::deserialize(fields)?;
                Ok(Completion::Complete { node, message })
            }
            Kind::Unhandled => {
                let (node, route, message) = Deserialize::deserialize(fields)?;
                Ok(Completion::Unhandled {
                    node,
                    route,
                    message,
                })
            }
        }
    }
}
