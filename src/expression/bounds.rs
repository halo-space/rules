use serde_json::Value;

use crate::Error;
use crate::size::{self, check_depth};

/// Limits for one intermediate value. Each check starts with a fresh byte budget.
#[derive(Debug, Clone, Copy)]
pub(super) struct Bounds {
    pub bytes: size::Budget,
    depth: usize,
    depth_name: &'static str,
}

impl Bounds {
    pub const fn new(bytes: size::Budget, depth: usize, depth_name: &'static str) -> Self {
        Self {
            bytes,
            depth,
            depth_name,
        }
    }

    pub fn checked(self, value: Value) -> Result<Value, Error> {
        self.check(&value)?;
        Ok(value)
    }

    pub fn check(mut self, value: &Value) -> Result<(), Error> {
        // Avoid serializing common scalars when their upper bound fits.
        match value {
            Value::Null => return self.bytes.reserve(4),
            Value::Bool(b) => return self.bytes.reserve(if *b { 4 } else { 5 }),
            Value::Number(n) if self.bytes.fits(20) && (n.is_i64() || n.is_u64()) => return Ok(()),
            Value::String(s) if self.bytes.fits(s.len().saturating_mul(6).saturating_add(2)) => {
                return Ok(());
            }
            _ => {}
        }
        check_depth(value, 0, self.depth, self.depth_name)?;
        self.bytes.charge(value)
    }

    pub fn child(self, value: &Value) -> Result<(), Error> {
        check_depth(value, 1, self.depth, self.depth_name)
    }

    pub fn array(self) -> Result<size::Budget, Error> {
        if self.depth == 0 {
            return Err(crate::limits::resource_limit_error(self.depth_name, 0, 1));
        }
        Ok(self.bytes)
    }
}
