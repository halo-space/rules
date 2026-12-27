use serde_json::Value;

use super::{Stack, compare, mismatch};
use crate::Error;
use crate::expression::operand::Operand;
use crate::expression::value::type_name;

/// Both sides have already been evaluated and charged in source order.
pub(in crate::expression) fn equal(
    left: &Operand<'_, '_>,
    right: &Operand<'_, '_>,
) -> Result<bool, Error> {
    match (Member::from(left), Member::from(right)) {
        (Member::Json(a), Member::Json(b)) => compare(a, b, &mut Stack::default()),
        (a, b) => Pairs::default().equal(a, b),
    }
}

/// The same logical list can come from input JSON or a completed literal.
#[derive(Clone, Copy)]
pub(in crate::expression) enum List<'a> {
    Values(&'a [Value]),
    Items(&'a [Operand<'a, 'a>]),
}

impl<'a> List<'a> {
    pub(in crate::expression) fn read(value: &'a Operand<'a, 'a>) -> Option<Self> {
        Member::from(value).list()
    }

    pub(in crate::expression) fn len(self) -> usize {
        match self {
            Self::Values(values) => values.len(),
            Self::Items(items) => items.len(),
        }
    }

    fn next(&mut self) -> Option<Member<'a>> {
        match self {
            Self::Values(values) => values.split_off_first().map(Member::Json),
            Self::Items(items) => items.split_off_first().map(Member::from),
        }
    }

    pub(in crate::expression) fn contains(
        mut self,
        needle: &Operand<'_, '_>,
    ) -> Result<bool, Error> {
        let expected = Member::from(needle);
        // Keep existing arrays on the direct JSON traversal.
        if let (Self::Values(values), Member::Json(value)) = (self, expected) {
            return super::contains(values, value);
        }
        let mut pairs = Pairs::default();
        while let Some(item) = self.next() {
            if pairs.equal(item, expected)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[derive(Clone, Copy)]
enum Member<'a> {
    Json(&'a Value),
    Text(&'a str),
    Array(&'a [Operand<'a, 'a>]),
}

impl<'a> From<&'a Operand<'a, 'a>> for Member<'a> {
    fn from(value: &'a Operand<'a, 'a>) -> Self {
        match value {
            Operand::Local(v) | Operand::Input(v) => Self::Json(v),
            Operand::Owned(v) => Self::Json(v),
            Operand::Text(text) => Self::Text(text),
            Operand::Array { items, .. } => Self::Array(items),
        }
    }
}

impl<'a> Member<'a> {
    fn list(self) -> Option<List<'a>> {
        match self {
            Self::Json(Value::Array(values)) => Some(List::Values(values)),
            Self::Array(items) => Some(List::Items(items)),
            Self::Json(_) | Self::Text(_) => None,
        }
    }

    fn kind(self) -> &'static str {
        match self {
            Self::Json(v) => type_name(v),
            Self::Text(_) => "string",
            Self::Array(_) => "array",
        }
    }
}

// A JSON subtree cannot contain a literal. Reuse both stacks across members
// and hand whole JSON pairs to the ordinary iterative equality check.
#[derive(Default)]
struct Pairs<'a> {
    arrays: Vec<(List<'a>, List<'a>)>,
    json: Stack<'a>,
}

impl<'a> Pairs<'a> {
    fn equal(&mut self, mut left: Member<'a>, mut right: Member<'a>) -> Result<bool, Error> {
        self.arrays.clear();
        loop {
            let matched = match (left, right) {
                (Member::Json(a), Member::Json(b)) => compare(a, b, &mut self.json)?,
                (Member::Text(a), Member::Text(b)) => a == b,
                (Member::Text(a), Member::Json(Value::String(b)))
                | (Member::Json(Value::String(b)), Member::Text(a)) => a == b,
                _ => {
                    let (Some(a), Some(b)) = (left.list(), right.list()) else {
                        return Err(mismatch(left.kind(), right.kind()));
                    };
                    if a.len() != b.len() {
                        return Ok(false);
                    }
                    if a.len() != 0 {
                        self.arrays.push((a, b));
                    }
                    true
                }
            };
            if !matched {
                return Ok(false);
            }
            loop {
                let Some((a, b)) = self.arrays.last_mut() else {
                    return Ok(true);
                };
                if let Some(pair) = a.next().zip(b.next()) {
                    (left, right) = pair;
                    break;
                }
                self.arrays.pop();
            }
        }
    }
}
