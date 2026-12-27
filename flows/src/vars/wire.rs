use std::fmt;

use serde::de::{DeserializeSeed, Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::Vars;
use crate::fields;

impl<'de> Deserialize<'de> for Vars {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_map(Record)
    }
}

struct Record;

impl<'de> Visitor<'de> for Record {
    type Value = Vars;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an object with a variables field")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Vars, A::Error> {
        let field = map
            .next_key::<Field>()?
            .ok_or_else(|| A::Error::missing_field("variables"))?;
        let vars = map.next_value_seed(field)?;
        if map.next_key::<Field>()?.is_some() {
            return Err(A::Error::duplicate_field("variables"));
        }
        Ok(vars)
    }
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "camelCase")]
enum Field {
    Variables,
}

// Decode the business map directly so paths, literal keys and numbers survive.
impl<'de> DeserializeSeed<'de> for Field {
    type Value = Vars;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Vars, D::Error> {
        match self {
            Self::Variables => fields::read(input).map(Vars::from),
        }
    }
}
