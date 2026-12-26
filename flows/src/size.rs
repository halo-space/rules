use std::io::{self, Write};

use serde::Serialize;

use crate::Error;
use crate::error::{Code, limit};

/// Count compact JSON after depth checks, stopping at the first excess write.
pub(super) fn measure(
    value: &impl Serialize,
    maximum: usize,
    resource: &str,
) -> Result<usize, Error> {
    let mut size = Size { maximum, bytes: 0 };
    serde_json::to_writer(&mut size, value).map_err(|error| {
        if error.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
            limit(resource, maximum, size.bytes)
        } else {
            Error::new(
                Code::InvalidMessage,
                format!("failed to encode {resource}: {error}"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_overflow_fails_even_at_the_largest_limit() {
        let mut size = Size {
            maximum: usize::MAX,
            bytes: usize::MAX - 1,
        };
        size.write_all(b"a").unwrap();
        let error = size.write_all(b"b").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::FileTooLarge);
        assert_eq!(size.bytes, usize::MAX);
    }
}
