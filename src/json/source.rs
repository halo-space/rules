use std::borrow::Cow;

use serde_json::Value;

/// JSON input for [`decode`](super::decode), rule compilation and Flow builds.
///
/// Pass `&str` or `&String` to borrow text for the duration of the call.
/// A `String` or `Value` transfers ownership. Results never borrow the source.
#[derive(Debug)]
pub enum Source<'a> {
    /// Original UTF-8 text, including whitespace and duplicate keys.
    Text(Cow<'a, str>),
    /// A value supplied by a caller or another serde boundary.
    Value(Value),
}

impl<'a> From<&'a str> for Source<'a> {
    fn from(input: &'a str) -> Self {
        Self::Text(Cow::Borrowed(input))
    }
}

impl<'a> From<&'a String> for Source<'a> {
    fn from(input: &'a String) -> Self {
        Self::from(input.as_str())
    }
}

impl From<String> for Source<'_> {
    fn from(input: String) -> Self {
        Self::Text(Cow::Owned(input))
    }
}

impl From<Value> for Source<'_> {
    fn from(input: Value) -> Self {
        Self::Value(input)
    }
}
