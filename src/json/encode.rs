use std::io::{self, Write};

use serde::Serialize;
use serde_json::ser::Formatter;

use super::depth;
use crate::Error;
use crate::error::Code;
use crate::limits::resource_limit_error;
use crate::size::Budget;

/// Prepares one complete, compact JSON document for transport.
///
/// Pass the outermost record, including any host wrappers. Arrays and objects
/// count towards the default JSON decoder's 127-container ceiling. The byte
/// limit applies to the encoded document. Local execution limits are separate.
///
/// # Errors
///
/// Returns [`Code::ResourceLimitExceeded`] for excessive depth or size, or
/// [`Code::InvalidJson`] for a serialization failure or an opaque raw fragment.
pub fn encode(value: &(impl Serialize + ?Sized), max_bytes: usize) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    let mut depth = Depth::default();
    let result = Budget::new("JSON bytes", max_bytes).format(
        value,
        |chunk| bytes.extend_from_slice(chunk),
        &mut depth,
        Code::InvalidJson,
    );
    if depth.0 > depth::MAX {
        return Err(resource_limit_error("JSON depth", depth::MAX, depth.0));
    }
    result?;
    Ok(bytes)
}

#[derive(Default)]
struct Depth(usize);

impl Depth {
    fn enter(&mut self) -> io::Result<()> {
        self.0 += 1;
        if self.0 > depth::MAX {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(())
    }
}

impl Formatter for &mut Depth {
    fn begin_array<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.enter()?;
        writer.write_all(b"[")
    }

    fn end_array<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0 -= 1;
        writer.write_all(b"]")
    }

    fn begin_object<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.enter()?;
        writer.write_all(b"{")
    }

    fn end_object<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.0 -= 1;
        writer.write_all(b"}")
    }

    // The arbitrary-precision serializer forwards number tokens verbatim.
    fn write_number_str<W: Write + ?Sized>(
        &mut self,
        writer: &mut W,
        token: &str,
    ) -> io::Result<()> {
        if !token
            .bytes()
            .all(|c| matches!(c, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E'))
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        writer.write_all(token.as_bytes())
    }

    // Raw fragments skip all the container callbacks above.
    fn write_raw_fragment<W: Write + ?Sized>(&mut self, _: &mut W, _: &str) -> io::Result<()> {
        Err(io::Error::other("raw JSON fragments are unsupported"))
    }
}
