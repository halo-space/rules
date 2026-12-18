use serde::Deserialize;
use serde_json::Value;

use super::output::Output;
use crate::{Error, error::Code};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Config {
    pub(super) rules: Value,
    #[serde(default)]
    pub(super) output: Output,
}

impl Config {
    pub(super) fn parse(value: &Value) -> Result<Self, Error> {
        // Serde also accepts positional sequences for a struct. The JSON contract
        // requires named fields and rejects null, arrays and extra properties.
        if !value.is_object() {
            return Err(Error::new(
                Code::InvalidConfiguration,
                "decision config must be an object",
            ));
        }
        Self::deserialize(value).map_err(|error| {
            Error::new(
                Code::InvalidConfiguration,
                format!("invalid decision configuration: {error}"),
            )
        })
    }
}
