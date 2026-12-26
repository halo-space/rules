use std::io::{self, Write};

use serde::Serialize;
use serde_json::Value;

use crate::Error;
use crate::error::Code;
use crate::limits::resource_limit_error;

/// Counts compact JSON bytes and stops encoding at the first excess write.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Budget {
    resource: &'static str,
    maximum: usize,
    used: usize,
}

impl Budget {
    pub(crate) const fn new(resource: &'static str, maximum: usize) -> Self {
        Self {
            resource,
            maximum,
            used: 0,
        }
    }

    pub(crate) fn reserve(&mut self, count: usize) -> Result<(), Error> {
        let total = self
            .used
            .checked_add(count)
            .ok_or_else(|| resource_limit_error(self.resource, self.maximum, usize::MAX))?;
        if total > self.maximum {
            return Err(resource_limit_error(self.resource, self.maximum, total));
        }
        self.used = total;
        Ok(())
    }

    pub(crate) const fn fits(&self, bytes: usize) -> bool {
        bytes <= self.maximum - self.used
    }

    pub(crate) const fn used(&self) -> usize {
        self.used
    }

    pub(crate) fn array(&mut self, len: usize) -> Result<(), Error> {
        self.reserve(2)?;
        self.reserve(len.saturating_sub(1))
    }

    pub(crate) fn charge(&mut self, value: &(impl Serialize + ?Sized)) -> Result<(), Error> {
        let mut next = *self;
        serde_json::to_writer(&mut next, value).map_err(|error| {
            if error.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
                resource_limit_error(self.resource, self.maximum, next.used)
            } else {
                Error::new(
                    Code::InvalidFact,
                    format!("failed to encode {}: {error}", self.resource),
                )
            }
        })?;
        *self = next;
        Ok(())
    }
}

impl Write for Budget {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let total = self.used.checked_add(bytes.len());
        self.used = total.unwrap_or(usize::MAX);
        if total.is_none() || self.used > self.maximum {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) fn check_depth(
    value: &Value,
    depth: usize,
    maximum: usize,
    resource: &str,
) -> Result<(), Error> {
    if depth >= maximum && (value.is_object() || value.is_array()) {
        return Err(resource_limit_error(
            resource,
            maximum,
            depth.saturating_add(1),
        ));
    }
    match value {
        Value::Array(values) => values
            .iter()
            .try_for_each(|child| check_depth(child, depth + 1, maximum, resource)),
        Value::Object(values) => values
            .values()
            .try_for_each(|child| check_depth(child, depth + 1, maximum, resource)),
        _ => Ok(()),
    }
}
