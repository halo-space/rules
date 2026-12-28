use serde_json::Value;

use crate::inspect::{Fields, Type};

/// A coarse JSON type. Unknown never proves a conflict.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Unknown,
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

impl Kind {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Null => "null",
            Self::Bool => "boolean",
            Self::Number => "number",
            Self::String => "string",
            Self::Array => "array",
            Self::Object => "object",
        }
    }

    pub(super) const fn of(value: &Value) -> Self {
        match value {
            Value::Null => Self::Null,
            Value::Bool(_) => Self::Bool,
            Value::Number(_) => Self::Number,
            Value::String(_) => Self::String,
            Value::Array(_) => Self::Array,
            Value::Object(_) => Self::Object,
        }
    }
}

/// Carry references through aliases, never copies of a host schema or payload.
#[derive(Clone, Copy)]
pub(super) enum Shape<'a> {
    Fact(&'a Fields),
    Object(&'a Fields),
    Array(&'a Type),
    Payload(&'a Value),
    List { item: Kind, slot: Option<usize> },
    Plain(Kind),
}

#[derive(Clone, Copy)]
pub(super) struct Hint<'a> {
    pub(super) shape: Shape<'a>,
    pub(super) optional: bool,
}

impl<'a> Hint<'a> {
    pub(super) const fn new(shape: Shape<'a>) -> Self {
        Self {
            shape,
            optional: false,
        }
    }

    pub(super) const fn plain(kind: Kind) -> Self {
        Self::new(Shape::Plain(kind))
    }

    pub(super) fn declared(mut field: &'a Type) -> Self {
        let mut optional = false;
        let shape = loop {
            match field {
                Type::Any => break Shape::Plain(Kind::Unknown),
                Type::Null => break Shape::Plain(Kind::Null),
                Type::Bool => break Shape::Plain(Kind::Bool),
                Type::Number => break Shape::Plain(Kind::Number),
                Type::String => break Shape::Plain(Kind::String),
                Type::Object(fields) => break Shape::Object(fields),
                Type::Array(item) => break Shape::Array(item),
                Type::Optional(inner) => {
                    optional = true;
                    field = inner;
                }
            }
        };
        Self { shape, optional }
    }

    pub(super) const fn kind(self) -> Kind {
        match self.shape {
            Shape::Plain(kind) => kind,
            Shape::Fact(_) | Shape::Object(_) => Kind::Object,
            Shape::Array(_) | Shape::List { .. } => Kind::Array,
            Shape::Payload(value) => Kind::of(value),
        }
    }

    pub(super) fn item(self) -> Self {
        match self.shape {
            Shape::Array(item) => Self::declared(item),
            Shape::List { item, .. } => Self::plain(item),
            Shape::Payload(_) | Shape::Plain(_) | Shape::Fact(_) | Shape::Object(_) => {
                Self::plain(Kind::Unknown)
            }
        }
    }

    /// Assigning null writes an explicit value even when a key can be absent.
    pub(super) fn assignment(mut self, mut value: Self) -> Option<(Kind, Kind)> {
        loop {
            let (expected, actual) = (self.kind(), value.kind());
            if expected == Kind::Unknown || actual == Kind::Unknown {
                return None;
            }
            if expected != actual {
                return Some((expected, actual));
            }
            if expected != Kind::Array {
                return None;
            }
            self = self.item();
            value = value.item();
        }
    }

    pub(super) fn compatible(self, other: Self) -> bool {
        let (left, right) = (self.kind(), other.kind());
        left == right
            || left == Kind::Unknown
            || right == Kind::Unknown
            || (self.optional && right == Kind::Null)
            || (other.optional && left == Kind::Null)
    }
}
