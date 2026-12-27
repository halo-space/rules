//! Bounded JSON encoding, document decoding and Serde support for business data.

pub(crate) mod depth;
mod document;
mod encode;
mod key;
mod reader;
pub(crate) mod record;
mod source;

pub(crate) use document::Document;
pub use encode::encode;
pub use reader::field;
pub(crate) use reader::{Data, object};
pub(crate) use record::record;
use serde_json::Value;
pub use source::Source;

use crate::Error;
use crate::error::{Code, Phase};
use crate::limits::resource_limit_error;
use crate::size::Budget;

/// Decodes and normalizes JSON text or an owned JSON value.
///
/// Borrowed text is checked for raw UTF-8 size in place before parsing.
/// Duplicate keys report the decoded member path and original parser position.
/// Literal keys remain members even when they match a numeric marker.
/// Both input forms are sorted recursively and checked for compact byte size
/// and nesting depth.
///
/// # Errors
///
/// Returns a rules error for invalid JSON, repeated keys, excessive nesting or
/// raw or compact JSON larger than `max_bytes`.
pub fn decode<'a>(input: impl Into<Source<'a>>, max_bytes: usize) -> Result<Value, Error> {
    input
        .into()
        .read("JSON bytes", max_bytes, invalid_json)?
        .normalize()
}

impl Source<'_> {
    pub(crate) fn read(
        self,
        resource: &'static str,
        max: usize,
        invalid: fn(&serde_json::Error) -> Error,
    ) -> Result<Document, Error> {
        let value = match self {
            Self::Text(text) => {
                if text.len() > max {
                    return Err(resource_limit_error(resource, max, text.len()));
                }
                reader::parse(&text)
                    .map_err(|(error, path)| invalid(&error).at(Phase::Compile, path))?
            }
            Self::Value(value) => value,
        };
        Document::new(value, Budget::new(resource, max))
    }
}

fn invalid_json(source: &serde_json::Error) -> Error {
    Error::new(Code::InvalidJson, format!("invalid JSON: {source}"))
}
