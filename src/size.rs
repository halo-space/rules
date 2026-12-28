use std::io::{self, Write};

use serde::Serialize;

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

    pub(crate) const fn maximum(&self) -> usize {
        self.maximum
    }

    pub(crate) const fn used(&self) -> usize {
        self.used
    }

    pub(crate) fn clear(&mut self) {
        self.used = 0;
    }

    pub(crate) fn array(&mut self, len: usize) -> Result<(), Error> {
        self.reserve(2)?;
        self.reserve(len.saturating_sub(1))
    }

    pub(crate) fn charge(&mut self, value: &(impl Serialize + ?Sized)) -> Result<(), Error> {
        self.encode(value, |_| {})
    }

    /// Pass each accepted compact write to the caller, committing the charge on success.
    pub(crate) fn encode(
        &mut self,
        value: &(impl Serialize + ?Sized),
        sink: impl FnMut(&[u8]),
    ) -> Result<(), Error> {
        self.format(
            value,
            sink,
            serde_json::ser::CompactFormatter,
            Code::InvalidFact,
        )
    }

    pub(crate) fn format(
        &mut self,
        value: &(impl Serialize + ?Sized),
        sink: impl FnMut(&[u8]),
        formatter: impl serde_json::ser::Formatter,
        invalid: Code,
    ) -> Result<(), Error> {
        let mut writer = Writer {
            budget: *self,
            sink,
        };
        let mut serializer = serde_json::Serializer::with_formatter(&mut writer, formatter);
        value.serialize(&mut serializer).map_err(|error| {
            if error.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
                resource_limit_error(self.resource, self.maximum, writer.budget.used)
            } else {
                Error::new(
                    invalid,
                    format!("failed to encode {}: {error}", self.resource),
                )
            }
        })?;
        *self = writer.budget;
        Ok(())
    }
}

struct Writer<F> {
    budget: Budget,
    sink: F,
}

impl<F: FnMut(&[u8])> Write for Writer<F> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let total = self.budget.used.checked_add(bytes.len());
        self.budget.used = total.unwrap_or(usize::MAX);
        if total.is_none() || self.budget.used > self.budget.maximum {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        (self.sink)(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
