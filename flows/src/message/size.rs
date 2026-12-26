use std::io::{self, Write};

use super::Message;
use crate::Error;
use crate::error::{Code, limit};

/// Count the full wire envelope after the structural checks.
pub(super) fn measure(message: &Message, maximum: usize) -> Result<usize, Error> {
    let mut size = Size { maximum, bytes: 0 };
    serde_json::to_writer(&mut size, message).map_err(|error| {
        if error.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
            limit("message bytes", maximum, size.bytes)
        } else {
            Error::new(
                Code::InvalidMessage,
                format!("failed to encode message: {error}"),
            )
        }
    })?;
    Ok(size.bytes)
}

struct Size {
    maximum: usize,
    bytes: usize,
}

impl Write for Size {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let total = self.bytes.checked_add(bytes.len());
        self.bytes = total.unwrap_or(usize::MAX);
        if total.is_none() || self.bytes > self.maximum {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
