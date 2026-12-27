use serde_json::Value;

use crate::{Error, json::depth, size};

/// Limits for one intermediate value. Each check starts with a fresh byte budget.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    pub(super) bytes: size::Budget,
    pub(super) depth: Depth,
}

impl Bounds {
    pub(super) const fn new(bytes: size::Budget, depth: usize, depth_name: &'static str) -> Self {
        Self {
            bytes,
            depth: Depth::new(depth, depth_name),
        }
    }

    pub(super) fn checked(self, value: Value) -> Result<Value, Error> {
        self.check(&value)?;
        Ok(value)
    }

    pub(crate) fn text(mut self, text: &str) -> Result<(), Error> {
        // Allow for quotes and the longest JSON escape per input byte.
        if self
            .bytes
            .fits(text.len().saturating_mul(6).saturating_add(2))
        {
            return Ok(());
        }
        self.bytes.charge(text)
    }

    pub(crate) fn check(mut self, value: &Value) -> Result<(), Error> {
        // Avoid serializing common scalars when their upper bound fits.
        match value {
            Value::Null => return self.bytes.reserve(4),
            Value::Bool(b) => return self.bytes.reserve(if *b { 4 } else { 5 }),
            Value::Number(n) if self.bytes.fits(20) && (n.is_i64() || n.is_u64()) => return Ok(()),
            Value::String(s) => return self.text(s),
            _ => {}
        }
        self.depth.check(value, 0)?;
        self.bytes.charge(value)
    }

    pub(super) fn array(self) -> Result<size::Budget, Error> {
        self.depth.container(0)?;
        Ok(self.bytes)
    }
}

/// Container checks shared by JSON values and evaluated array elements.
#[derive(Debug, Clone, Copy)]
pub(super) struct Depth {
    max: usize,
    name: &'static str,
}

impl Depth {
    pub(super) const fn new(max: usize, name: &'static str) -> Self {
        Self { max, name }
    }

    pub(super) fn max(self) -> usize {
        self.max.min(depth::MAX)
    }

    pub(super) fn check(self, value: &Value, parents: usize) -> Result<(), Error> {
        depth::check(value, parents, self.max, self.name)
    }

    pub(super) fn container(self, parents: usize) -> Result<(), Error> {
        let max = self.max();
        if parents >= max {
            return Err(crate::limits::resource_limit_error(self.name, max, max + 1));
        }
        Ok(())
    }
}
