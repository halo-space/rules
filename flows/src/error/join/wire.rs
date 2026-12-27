use std::fmt;

use serde::de::value::{MapAccessDeserializer, SeqAccessDeserializer};
use serde::de::{DeserializeSeed, Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::Join;

impl<'de> Deserialize<'de> for Join {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_map(Record)
    }
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "camelCase")]
enum Field {
    Type,
    Data,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "camelCase")]
enum Kind {
    Input,
    Missing,
}

struct Record;

impl<'de> Visitor<'de> for Record {
    type Value = Join;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a join error object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Join, A::Error> {
        let mut kind = None;
        let mut data = None;
        while let Some(field) = map.next_key()? {
            match field {
                Field::Type if kind.is_some() => return Err(A::Error::duplicate_field("type")),
                Field::Data if data.is_some() => return Err(A::Error::duplicate_field("data")),
                Field::Type => kind = Some(map.next_value_seed(Tag(data.as_ref()))?),
                Field::Data => data = Some(map.next_value_seed(Data(kind.as_ref()))?),
            }
        }
        kind.ok_or_else(|| A::Error::missing_field("type"))?;
        data.ok_or_else(|| A::Error::missing_field("data"))
    }
}

// The object and array shapes identify the two variants even when data
// comes first. Check the second field while its source path is still active.
struct Tag<'a>(Option<&'a Join>);

impl<'de> DeserializeSeed<'de> for Tag<'_> {
    type Value = Kind;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Kind, D::Error> {
        let kind = Kind::deserialize(input)?;
        match (self.0, &kind) {
            (Some(Join::Input { .. }), Kind::Missing) | (Some(Join::Missing(_)), Kind::Input) => {
                Err(D::Error::custom("join type does not match data"))
            }
            _ => Ok(kind),
        }
    }
}

struct Data<'a>(Option<&'a Kind>);

impl<'de> DeserializeSeed<'de> for Data<'_> {
    type Value = Join;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Join, D::Error> {
        match self.0 {
            Some(Kind::Input) => input.deserialize_map(self),
            Some(Kind::Missing) => input.deserialize_seq(self),
            None => input.deserialize_any(self),
        }
    }
}

impl<'de> Visitor<'de> for Data<'_> {
    type Value = Join;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(Kind::Input) => f.write_str("a join input object"),
            Some(Kind::Missing) => f.write_str("an array of missing node names"),
            None => f.write_str("a join input object or an array of missing node names"),
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Join, A::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Input {
            node: String,
            step: usize,
        }

        let Input { node, step } = Input::deserialize(MapAccessDeserializer::new(map))?;
        Ok(Join::Input { node, step })
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Join, A::Error> {
        Vec::deserialize(SeqAccessDeserializer::new(seq)).map(Join::Missing)
    }
}
