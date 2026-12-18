use serde_json::Value;

use super::Scope;
use super::bounds::Bounds;
use super::function::Function;
use crate::error::Error;
use crate::size::Budget;

/// Both lists include brackets and separators. Argument lists do not add
/// a container to the depth of an individual argument.
pub(super) struct Items<'a> {
    kind: Kind<'a>,
    values: Vec<Value>,
    budget: Budget,
}

enum Kind<'a> {
    Array(Bounds),
    Args(&'a Function),
}

impl<'a> Items<'a> {
    pub fn args(function: &'a Function, len: usize, max: usize) -> Result<Self, Error> {
        Self::new(
            Kind::Args(function),
            len,
            Budget::new("argument bytes", max),
        )
    }

    pub fn array(len: usize, bounds: Bounds) -> Result<Self, Error> {
        Self::new(Kind::Array(bounds), len, bounds.array()?)
    }

    fn new(kind: Kind<'a>, len: usize, mut budget: Budget) -> Result<Self, Error> {
        budget.array(len)?;
        Ok(Self {
            kind,
            values: Vec::with_capacity(len),
            budget,
        })
    }

    pub fn push(&mut self, value: Value) -> Result<(), Error> {
        if let Kind::Array(bounds) = self.kind {
            bounds.child(&value)?;
        }
        self.budget.charge(&value)?;
        self.values.push(value);
        Ok(())
    }

    pub fn finish(self, scope: &Scope<'_>) -> Result<Value, Error> {
        match self.kind {
            Kind::Array(_) => Ok(Value::Array(self.values)),
            Kind::Args(function) => scope.budget.call(function, &self.values),
        }
    }
}
