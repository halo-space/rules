use serde_json::Value;

use super::function::Function;

#[derive(Debug, Clone)]
pub(crate) enum Expr {
    Literal(Value),
    Array(Vec<Expr>),
    Path(Path),
    Call {
        function: Function,
        args: Vec<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    StringContains,
    StringStartsWith,
    StringEndsWith,
    StringLength,
    StringLower,
    StringUpper,
    StringTrim,
    ListContains,
    ListLength,
    DateBefore,
    DateAfter,
    DateBetween,
    Exists,
    IsMissing,
    IsNull,
}

impl Builtin {
    pub(crate) fn parse(name: &str) -> Option<Self> {
        match name {
            "string.contains" => Some(Self::StringContains),
            "string.startsWith" => Some(Self::StringStartsWith),
            "string.endsWith" => Some(Self::StringEndsWith),
            "string.length" => Some(Self::StringLength),
            "string.lower" => Some(Self::StringLower),
            "string.upper" => Some(Self::StringUpper),
            "string.trim" => Some(Self::StringTrim),
            "list.contains" => Some(Self::ListContains),
            "list.length" => Some(Self::ListLength),
            "date.before" => Some(Self::DateBefore),
            "date.after" => Some(Self::DateAfter),
            "date.between" => Some(Self::DateBetween),
            "exists" => Some(Self::Exists),
            "is_missing" => Some(Self::IsMissing),
            "is_null" => Some(Self::IsNull),
            _ => None,
        }
    }

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::StringContains => "string.contains",
            Self::StringStartsWith => "string.startsWith",
            Self::StringEndsWith => "string.endsWith",
            Self::StringLength => "string.length",
            Self::StringLower => "string.lower",
            Self::StringUpper => "string.upper",
            Self::StringTrim => "string.trim",
            Self::ListContains => "list.contains",
            Self::ListLength => "list.length",
            Self::DateBefore => "date.before",
            Self::DateAfter => "date.after",
            Self::DateBetween => "date.between",
            Self::Exists => "exists",
            Self::IsMissing => "is_missing",
            Self::IsNull => "is_null",
        }
    }

    pub(crate) const fn arity(self) -> usize {
        match self {
            Self::StringContains
            | Self::StringStartsWith
            | Self::StringEndsWith
            | Self::ListContains
            | Self::DateBefore
            | Self::DateAfter => 2,
            Self::StringLength
            | Self::StringLower
            | Self::StringUpper
            | Self::StringTrim
            | Self::ListLength
            | Self::Exists
            | Self::IsMissing
            | Self::IsNull => 1,
            Self::DateBetween => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Path {
    pub root: String,
    pub fields: Vec<Segment>,
    pub optional: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Segment {
    Field(String),
    Index(usize),
    Key(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnaryOp {
    Not,
    Neg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    In,
    NotIn,
    Gt,
    Gte,
    Lt,
    Lte,
    And,
    Or,
}
