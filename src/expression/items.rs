use serde_json::Value;

use super::Calls;
use super::function::Function;
use crate::error::Error;
use crate::size::Budget;

/// Collects the values of an array literal or a function call.
pub(super) enum Items<'a> {
    Array(Vec<Value>, Option<Budget>),
    Args(&'a Function, Vec<Value>),
}

impl<'a> Items<'a> {
    pub(super) fn args(function: &'a Function, len: usize) -> Self {
        Self::Args(function, Vec::with_capacity(len))
    }

    pub(super) fn array(len: usize, max_bytes: Option<usize>) -> Result<Self, Error> {
        let mut budget = max_bytes.map(|max| Budget::new("payload bytes", max));
        if let Some(budget) = &mut budget {
            // Two brackets and one comma between each pair of items.
            budget.reserve(2 + len.saturating_sub(1))?;
        }
        Ok(Self::Array(Vec::with_capacity(len), budget))
    }

    pub(super) fn push(&mut self, value: Value) -> Result<(), Error> {
        match self {
            Self::Args(_, values) => values.push(value),
            Self::Array(values, budget) => {
                if let Some(budget) = budget {
                    budget.charge(&value)?;
                }
                values.push(value);
            }
        }
        Ok(())
    }

    pub(super) fn finish(self, calls: Option<&Calls>) -> Result<Value, Error> {
        match self {
            Self::Args(function, values) => function.call(&values, calls),
            Self::Array(values, _) => Ok(Value::Array(values)),
        }
    }
}
