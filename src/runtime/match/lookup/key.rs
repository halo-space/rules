use serde_json::Value;

use crate::Fact;
use crate::expression::{Bounds, NumberKey, number_key};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Text,
    Bool,
    Number,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub(super) enum Key<'a> {
    Text(&'a str),
    Bool(bool),
    Number(NumberKey),
}

impl<'a> Key<'a> {
    pub(super) const fn kind(&self) -> Kind {
        match self {
            Self::Text(_) => Kind::Text,
            Self::Bool(_) => Kind::Bool,
            Self::Number(_) => Kind::Number,
        }
    }

    /// A failed probe declines the optimization. Only ordered evaluation
    /// knows whether this operand is reached and which error comes first.
    pub(super) fn read(fact: &'a Fact, path: &[String], bounds: Bounds) -> Option<Self> {
        let (first, rest) = path.split_first()?;
        let mut value = match first.as_str() {
            "id" if rest.is_empty() => return Self::text(&fact.id, bounds),
            "type" if rest.is_empty() => return Self::text(&fact.fact_type, bounds),
            "id" | "type" => return None,
            "data" => &fact.data,
            field => fact.data.as_object()?.get(field)?,
        };
        for field in rest {
            value = value.as_object()?.get(field)?;
        }

        match value {
            Value::String(s) => Self::text(s, bounds),
            Value::Bool(flag) => {
                bounds.check(value).ok()?;
                Some(Self::Bool(*flag))
            }
            Value::Number(n) => {
                // Normalization can shorten a number, e.g. 100.0 to 100.
                bounds.check(value).ok()?;
                number_key(n).map(Self::Number)
            }
            Value::Null | Value::Array(_) | Value::Object(_) => None,
        }
    }

    fn text(value: &'a str, bounds: Bounds) -> Option<Self> {
        bounds.text(value).ok()?;
        Some(Self::Text(value))
    }
}
