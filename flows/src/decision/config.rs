use serde::{Deserialize, de::IgnoredAny};
use serde_json::Value;

use super::output::Output;
use crate::{Error, definition::schema, error::Code};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Config {
    #[serde(rename = "rules")]
    _rules: IgnoredAny,
    #[serde(default)]
    output: Output,
}

impl Config {
    pub(super) fn parse(value: &Value) -> Result<(&Value, Output), Error> {
        // Serde also accepts positional sequences for a struct. The JSON contract
        // requires named fields and rejects null, arrays and extra properties.
        if !value.is_object() {
            return Err(Error::new(
                Code::InvalidConfiguration,
                "decision config must be an object",
            ));
        }
        let config: Self = serde_path_to_error::deserialize(value).map_err(|error| {
            Error::new(
                Code::InvalidConfiguration,
                format!("invalid decision configuration: {}", error.inner()),
            )
            .at(schema::locate(value, error.path(), &["rules"]))
        })?;
        // Only the rule compiler should interpret this subtree.
        Ok((&value["rules"], config.output))
    }
}
