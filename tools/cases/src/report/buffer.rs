//! Count the exact encoded cases array. Once it cannot be published, only count.
use std::io::{self, BufReader, BufWriter, Seek, Write};

use tempfile::SpooledTempFile;

const MEMORY: usize = 1024 * 1024;
// Transfer large rows in batches. The writer is dropped before the reader opens.
const CHUNK: usize = 128 * 1024;
const BRACKETS: u64 = 2;

pub(super) struct Buffer {
    file: Option<BufWriter<SpooledTempFile>>,
    limit: u64,
    bytes: u64,
}

impl Buffer {
    pub(super) fn new(limit: u64) -> Self {
        Self {
            file: Some(BufWriter::with_capacity(
                CHUNK,
                tempfile::spooled_tempfile(MEMORY),
            )),
            limit,
            // The enclosing brackets are emitted with the summary.
            bytes: BRACKETS,
        }
    }

    pub(super) fn push<T>(
        &mut self,
        index: usize,
        encode: impl FnOnce(&mut dyn Write) -> crate::Result<T>,
    ) -> crate::Result<T> {
        if index != 0 {
            self.write_all(b",")?;
        }
        let value = encode(self)?;
        // Attribute a deferred storage failure to the case that wrote it.
        self.flush()?;
        Ok(value)
    }

    pub(super) fn limit(&self) -> u64 {
        self.limit
    }

    pub(super) fn bytes(&self) -> u64 {
        self.bytes
    }

    pub(super) fn exceeded(&self) -> bool {
        self.file.is_none()
    }

    pub(super) fn reader(self) -> io::Result<(BufReader<SpooledTempFile>, u64)> {
        let file = self
            .file
            .ok_or_else(|| io::Error::other("incomplete report"))?;
        let mut rows = file.into_inner().map_err(io::IntoInnerError::into_error)?;
        let expected = self.bytes - BRACKETS;
        if rows.stream_position()? != expected {
            return Err(io::Error::other("incomplete report storage"));
        }
        rows.rewind()?;
        Ok((BufReader::with_capacity(CHUNK, rows), expected))
    }
}

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes = self
            .bytes
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| io::Error::other("report byte count overflow"))?;
        if self.bytes > self.limit {
            self.file = None;
        } else if let Some(file) = &mut self.file {
            file.write_all(bytes)?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if let Some(file) = &mut self.file {
            file.flush()?;
        }
        Ok(())
    }
}
