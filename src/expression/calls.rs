use std::cell::Cell;

use serde_json::Value;

use crate::size::{Budget, check_depth};
use crate::{Error, Limits};

/// Shared across every expression scope in one compilation or one run.
#[derive(Debug)]
pub(crate) struct Calls {
    count: Cell<Budget>,
    bytes: Cell<Budget>,
    depth: usize,
}

impl Calls {
    pub(crate) const fn new(limits: &Limits) -> Self {
        Self {
            count: Cell::new(Budget::new("function calls", limits.max_calls)),
            bytes: Cell::new(Budget::new("function result bytes", limits.max_call_bytes)),
            depth: limits.max_expression_depth,
        }
    }

    pub(super) fn reserve(&self) -> Result<(), Error> {
        let mut count = self.count.get();
        count.reserve(1)?;
        self.count.set(count);
        Ok(())
    }

    pub(super) fn charge(&self, result: &Value) -> Result<(), Error> {
        check_depth(result, 0, self.depth, "function result depth")?;
        let mut bytes = self.bytes.get();
        bytes.charge(result)?;
        self.bytes.set(bytes);
        Ok(())
    }
}
