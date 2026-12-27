use std::fmt;

use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Deserializer};

use super::Parts;

// Derived structs also accept sequences. Require a map first, then let
// Parts read the original fields directly, without buffering business JSON.
pub(super) fn read<'de, D: Deserializer<'de>>(input: D) -> Result<Parts, D::Error> {
    input.deserialize_map(Object)
}

struct Object;

impl<'de> Visitor<'de> for Object {
    type Value = Parts;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a message object with payload and metadata")
    }

    fn visit_map<A: MapAccess<'de>>(self, input: A) -> Result<Parts, A::Error> {
        Parts::deserialize(MapAccessDeserializer::new(input))
    }
}
