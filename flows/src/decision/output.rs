use rules::Decision;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::{Error, error::Code};

#[derive(Default)]
pub(super) enum Output {
    #[default]
    Decision,
    Facts,
}

impl<'de> Deserialize<'de> for Output {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        match <&str>::deserialize(input)? {
            "decision" => Ok(Self::Decision),
            "facts" => Ok(Self::Facts),
            name => Err(serde::de::Error::unknown_variant(
                name,
                &["decision", "facts"],
            )),
        }
    }
}

impl Output {
    pub(super) fn encode(&self, decision: Decision) -> Result<Value, Error> {
        match self {
            Self::Decision => serde_json::to_value(decision),
            Self::Facts => serde_json::to_value(decision.facts),
        }
        .map_err(|error| {
            Error::new(
                Code::ComponentExecution,
                format!("cannot serialize decision output: {error}"),
            )
        })
    }
}
