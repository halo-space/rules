use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::{Error, depth, size};

mod count;

/// A payload and its transport metadata.
///
/// JSON requires exactly `payload` and `metadata` in a named object.
/// The payload accepts any JSON value. Metadata is an object of JSON values.
///
/// Construction preserves the supplied values. [`Runner::check`](crate::Runner::check)
/// and execution allow up to 127 nested arrays or objects in the payload and
/// in each metadata value separately. Dropping an unchecked message is safe.
#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Message {
    #[serde(deserialize_with = "read")]
    parts: Parts,
    // Only a complete measurement of both immutable parts permits ordinary drop.
    #[serde(skip)]
    bytes: OnceLock<usize>,
}

// Decode both parts together so even in-place deserialization replaces the
// entire message, including its private measurement.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename = "Message", deny_unknown_fields)]
struct Parts {
    #[serde(deserialize_with = "rules::json::field")]
    payload: Value,
    #[serde(deserialize_with = "crate::fields::read")]
    metadata: BTreeMap<String, Value>,
}

fn read<'de, D: Deserializer<'de>>(input: D) -> Result<Parts, D::Error> {
    crate::record::read(input, "a message object with payload and metadata")
}

impl Message {
    #[must_use]
    pub fn new(payload: impl Into<Value>) -> Self {
        Self::with_metadata(payload, BTreeMap::new())
    }

    #[must_use]
    pub fn with_metadata(payload: impl Into<Value>, metadata: BTreeMap<String, Value>) -> Self {
        Self {
            parts: Parts {
                payload: payload.into(),
                metadata,
            },
            bytes: OnceLock::new(),
        }
    }

    #[must_use]
    pub const fn payload(&self) -> &Value {
        &self.parts.payload
    }

    #[must_use]
    pub const fn metadata(&self) -> &BTreeMap<String, Value> {
        &self.parts.metadata
    }

    /// Transfers both original parts, including any unchecked values.
    /// The caller is responsible for handling and dropping the raw JSON.
    #[must_use]
    pub fn into_parts(mut self) -> (Value, BTreeMap<String, Value>) {
        (
            self.parts.payload.take(),
            std::mem::take(&mut self.parts.metadata),
        )
    }

    pub(crate) fn size(&self, maximum: usize) -> Result<usize, Error> {
        if let Some(&bytes) = self.bytes.get() {
            if bytes <= maximum {
                return Ok(bytes);
            }
            // A tighter ceiling reports the first excessive write, not the final length.
            return size::measure(self, maximum, "message bytes");
        }
        depth::check(&self.parts.payload, "message depth")?;
        for value in self.parts.metadata.values() {
            depth::check(value, "metadata depth")?;
        }
        let bytes = size::measure(self, maximum, "message bytes")?;
        // Concurrent readers of the same message compute the same length.
        let _ = self.bytes.set(bytes);
        Ok(bytes)
    }
}

impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        self.parts == other.parts
    }
}

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { parts, bytes: _ } = self;
        f.debug_struct("Message")
            .field("payload", &parts.payload)
            .field("metadata", &parts.metadata)
            .finish()
    }
}

impl Drop for Message {
    fn drop(&mut self) {
        if self.bytes.get().is_some() {
            return;
        }
        // Cancellation and early errors can bypass admission entirely.
        depth::discard(&mut self.parts.payload);
        for value in self.parts.metadata.values_mut() {
            depth::discard(value);
        }
    }
}

#[cfg(test)]
mod tests;
