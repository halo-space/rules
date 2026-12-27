use serde::{Deserialize, Deserializer, Serialize};

use super::{Code, Join};
use crate::Error;

/// A stable, serializable snapshot of one Flow error.
/// Unknown fields are rejected. Keep host extensions outside this object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Info {
    #[serde(deserialize_with = "read")]
    fields: Fields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Info", rename_all = "camelCase", deny_unknown_fields)]
struct Fields {
    code: Code,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    node: Option<String>,
    step: Option<usize>,
    source: Option<rules::error::Info>,
    join: Option<Join>,
}

fn read<'de, D: Deserializer<'de>>(input: D) -> Result<Fields, D::Error> {
    crate::record::read(input, "a Flow error object")
}

impl Info {
    #[must_use]
    pub const fn code(&self) -> Code {
        self.fields.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.fields.message
    }

    /// The affected definition field or decision input, when known.
    /// Input paths start at `payload` of the executing node, e.g. `payload[1].id`.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        self.fields.path.as_deref()
    }

    #[must_use]
    pub fn node(&self) -> Option<&str> {
        self.fields.node.as_deref()
    }

    #[must_use]
    pub const fn step(&self) -> Option<usize> {
        self.fields.step
    }

    #[must_use]
    pub const fn source(&self) -> Option<&rules::error::Info> {
        self.fields.source.as_ref()
    }

    #[must_use]
    pub const fn join(&self) -> Option<&Join> {
        self.fields.join.as_ref()
    }
}

impl From<&Error> for Info {
    fn from(error: &Error) -> Self {
        Self {
            fields: Fields {
                code: error.code(),
                message: error.message().to_owned(),
                path: error.path().map(str::to_owned),
                node: error.node().map(str::to_owned),
                step: error.step(),
                source: error.cause.as_deref().map(rules::error::Info::from),
                join: error.join().cloned(),
            },
        }
    }
}
