use std::borrow::Cow;

use serde::{Serialize, Serializer};
use serde_json::Value;

use super::bounds::Depth;
use super::value::{as_bool, eval_error, type_name};
use crate::{Error, size};

/// Operands are fully evaluated. Only materializing owned JSON can wait.
#[derive(Debug)]
pub(crate) enum Operand<'eval, 'input> {
    Input(&'input Value),
    Local(&'eval Value),
    Text(&'eval str),
    Owned(Value),
    Array { items: Vec<Self>, held: usize },
}

impl<'a, 'input: 'a> Serialize for Operand<'a, 'input> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Local(value) | Self::Input(value) => value.serialize(serializer),
            Self::Text(text) => serializer.serialize_str(text),
            Self::Owned(value) => value.serialize(serializer),
            Self::Array { items, .. } => items.serialize(serializer),
        }
    }
}

impl<'eval, 'input: 'eval> Operand<'eval, 'input> {
    pub(super) fn kind(&self) -> &'static str {
        match self {
            Self::Local(value) | Self::Input(value) => type_name(value),
            Self::Owned(value) => type_name(value),
            Self::Text(_) => "string",
            Self::Array { .. } => "array",
        }
    }

    pub(super) fn boolean(&self) -> Result<bool, Error> {
        match self {
            Self::Local(value) | Self::Input(value) => as_bool(value),
            Self::Owned(value) => as_bool(value),
            Self::Text(_) => Err(eval_error("expected boolean, found string")),
            Self::Array { .. } => Err(eval_error("expected boolean, found array")),
        }
    }

    /// A temporary consumer can borrow local results too.
    pub(super) fn resolve(self) -> Cow<'eval, Value> {
        match self {
            Self::Local(value) | Self::Input(value) => Cow::Borrowed(value),
            other => Cow::Owned(other.into_owned()),
        }
    }

    /// Only immutable inputs outlive a write into the slot table.
    pub(super) fn retain(self) -> Cow<'input, Value> {
        match self {
            Self::Input(value) => Cow::Borrowed(value),
            other => Cow::Owned(other.into_owned()),
        }
    }

    pub(crate) fn into_owned(self) -> Value {
        match self {
            Self::Local(value) | Self::Input(value) => value.clone(),
            Self::Text(text) => Value::String(text.to_owned()),
            Self::Owned(value) => value,
            Self::Array { items, .. } => {
                Value::Array(items.into_iter().map(Self::into_owned).collect())
            }
        }
    }

    /// The enclosing group already measured the entire logical value.
    pub(super) fn held(&self, encoded: usize) -> usize {
        match self {
            Self::Input(_) | Self::Local(_) | Self::Text(_) => 0,
            Self::Owned(_) => encoded,
            Self::Array { held, .. } => *held,
        }
    }

    pub(super) fn reserve(&self, bytes: &mut size::Budget) -> Result<(), Error> {
        match self {
            Self::Owned(value) => bytes.charge(value),
            Self::Array { held, .. } => bytes.reserve(*held),
            Self::Input(_) | Self::Local(_) | Self::Text(_) => Ok(()),
        }
    }

    /// Check a completed expression inside a fact or template before copying it.
    pub(crate) fn embedded(&self, parents: usize, name: &'static str) -> Result<(), Error> {
        self.nested(Depth::new(crate::json::depth::MAX, name), parents)
    }

    /// Constructed arrays are bounded by the expression and JSON depth limits.
    pub(super) fn nested(&self, bounds: Depth, parents: usize) -> Result<(), Error> {
        match self {
            Self::Local(value) | Self::Input(value) => bounds.check(value, parents),
            Self::Text(_) => Ok(()),
            Self::Owned(value) => bounds.check(value, parents),
            Self::Array { items, .. } => {
                bounds.container(parents)?;
                for item in items {
                    item.nested(bounds, parents + 1)?;
                }
                Ok(())
            }
        }
    }
}
