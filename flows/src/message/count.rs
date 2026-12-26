//! Check depth and count compact bytes in one traversal for staging.
use serde_json::Value;

use super::Message;
use crate::{depth, size};

// Compact Message framing; the payload and metadata entries are counted below.
const ENVELOPE: usize = br#"{"payload":null,"metadata":{}}"#.len() - b"null".len();

impl Message {
    /// A rejected message may need a detailed diagnostic from `size`.
    /// Never certify a partial walk for ordinary drop.
    pub(crate) fn count(&self, maximum: usize) -> Option<usize> {
        if let Some(&bytes) = self.bytes.get() {
            return (bytes <= maximum).then_some(bytes);
        }

        let mut count = Count(maximum);
        count.take(ENVELOPE)?;
        count.value(self.payload(), depth::MAX)?;
        count.fields(self.metadata(), depth::MAX)?;
        let bytes = maximum - count.0;
        let _ = self.bytes.set(bytes);
        Some(bytes)
    }
}

struct Count(usize);

impl Count {
    fn take(&mut self, bytes: usize) -> Option<()> {
        self.0 = self.0.checked_sub(bytes)?;
        Some(())
    }

    fn fields<'a>(
        &mut self,
        fields: impl IntoIterator<Item = (&'a String, &'a Value)>,
        depth: usize,
    ) -> Option<()> {
        for (i, (key, value)) in fields.into_iter().enumerate() {
            self.take(1 + usize::from(i > 0))?; // colon and optional comma
            self.string(key)?;
            self.value(value, depth)?;
        }
        Some(())
    }

    fn string(&mut self, text: &str) -> Option<()> {
        if text.len() > self.0 {
            return None;
        }
        // Count in bulk for plain text. Leave JSON escaping to serde_json.
        let special = text
            .bytes()
            .filter(|&b| matches!(b, 0..=31 | b'"' | b'\\'))
            .count();
        if special == 0 {
            self.take(2)?;
            self.take(text.len())
        } else {
            self.take(size::measure(&text, self.0, "message bytes").ok()?)
        }
    }

    fn value(&mut self, value: &Value, depth: usize) -> Option<()> {
        match value {
            Value::Null | Value::Bool(true) => self.take(4),
            Value::Bool(false) => self.take(5),
            Value::String(text) => self.string(text),
            Value::Number(number) => {
                if let Some(n) = number.as_u64() {
                    self.take(1 + n.checked_ilog10().unwrap_or(0) as usize)
                } else {
                    self.take(size::measure(number, self.0, "message bytes").ok()?)
                }
            }
            Value::Array(items) => {
                let depth = depth.checked_sub(1)?;
                self.take(2)?;
                self.take(items.len().saturating_sub(1))?;
                for item in items {
                    self.value(item, depth)?;
                }
                Some(())
            }
            Value::Object(fields) => {
                let depth = depth.checked_sub(1)?;
                self.take(2)?;
                self.fields(fields, depth)
            }
        }
    }
}
