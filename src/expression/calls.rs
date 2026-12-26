use std::cell::Cell;

use serde_json::Value;

use crate::Error;
use crate::json::depth;
use crate::size::Budget;

/// Shared across every expression scope in one compilation or one run.
#[derive(Debug)]
pub(crate) struct Calls {
    count: Cell<Budget>,
    bytes: Cell<Budget>,
    depth: usize,
}

impl Calls {
    pub(crate) const fn new(count: usize, bytes: usize, depth: usize) -> Self {
        Self {
            count: Cell::new(Budget::new("function calls", count)),
            bytes: Cell::new(Budget::new("function result bytes", bytes)),
            depth,
        }
    }

    pub(super) fn reserve(&self) -> Result<(), Error> {
        let mut count = self.count.get();
        count.reserve(1)?;
        self.count.set(count);
        Ok(())
    }

    pub(super) fn charge(&self, result: Value) -> Result<Value, Error> {
        if let Err(error) = depth::check(&result, 0, self.depth, "function result depth") {
            depth::discard([result]);
            return Err(error);
        }
        let mut bytes = self.bytes.get();
        bytes.charge(&result)?;
        self.bytes.set(bytes);
        Ok(result)
    }
}
