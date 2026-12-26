use std::borrow::Cow;
use std::ops::Deref;

use serde_json::Value;

/// Only an immutable input can be borrowed beyond the current evaluation.
/// A local reference may point into the very slot table we are filling.
#[derive(Debug)]
pub(super) enum Operand<'eval, 'input> {
    Input(&'input Value),
    Local(&'eval Value),
    Owned(Value),
}

impl<'input> Operand<'_, 'input> {
    pub(super) fn retain(self) -> Cow<'input, Value> {
        match self {
            Self::Input(value) => Cow::Borrowed(value),
            Self::Local(value) => Cow::Owned(value.clone()),
            Self::Owned(value) => Cow::Owned(value),
        }
    }

    pub(super) fn into_owned(self) -> Value {
        self.retain().into_owned()
    }
}

impl<'eval, 'input: 'eval> Deref for Operand<'eval, 'input> {
    type Target = Value;

    fn deref(&self) -> &Value {
        match self {
            Self::Local(value) | Self::Input(value) => value,
            Self::Owned(value) => value,
        }
    }
}
