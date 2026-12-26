use std::collections::BTreeMap;
use std::io::{self, Write};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Error;
use crate::error::{Code, limit};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    payload: Value,
    metadata: BTreeMap<String, Value>,
}

impl Message {
    #[must_use]
    pub fn new(payload: impl Into<Value>) -> Self {
        Self {
            payload: payload.into(),
            metadata: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with_metadata(payload: impl Into<Value>, metadata: BTreeMap<String, Value>) -> Self {
        Self {
            payload: payload.into(),
            metadata,
        }
    }

    #[must_use]
    pub const fn payload(&self) -> &Value {
        &self.payload
    }

    #[must_use]
    pub const fn metadata(&self) -> &BTreeMap<String, Value> {
        &self.metadata
    }

    #[must_use]
    pub fn into_parts(self) -> (Value, BTreeMap<String, Value>) {
        (self.payload, self.metadata)
    }

    pub(crate) fn size(&self, maximum: usize) -> Result<usize, Error> {
        let mut size = Size { maximum, bytes: 0 };
        serde_json::to_writer(&mut size, self).map_err(|error| {
            if error.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
                limit("message bytes", maximum, size.bytes)
            } else {
                Error::new(
                    Code::InvalidMessage,
                    format!("failed to encode message: {error}"),
                )
            }
        })?;
        Ok(size.bytes)
    }
}

struct Size {
    maximum: usize,
    bytes: usize,
}

impl Write for Size {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let total = self.bytes.checked_add(bytes.len());
        self.bytes = total.unwrap_or(usize::MAX);
        if total.is_none() || self.bytes > self.maximum {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
