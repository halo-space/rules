use blake3::Hasher;
use serde_json::Value;

use crate::{Error, json::Document};

const BLOCK: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Digest {
    pub(super) bytes: usize,
    pub(super) hash: [u8; 32],
}

pub(super) fn encode(document: Document) -> Result<(Value, Digest), Error> {
    let mut writer = Writer::new();
    let (value, bytes) = document.encode(|part| writer.write(part))?;
    Ok((
        value,
        Digest {
            bytes,
            hash: writer.finish(),
        },
    ))
}

/// Batch short JSON fragments and pass large strings straight to the hasher.
struct Writer {
    hasher: Option<Hasher>,
    buffer: [u8; BLOCK],
    used: usize,
}

impl Writer {
    #[inline]
    fn new() -> Self {
        Self {
            hasher: None,
            buffer: [0; BLOCK],
            used: 0,
        }
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let available = BLOCK - self.used;
        if bytes.len() > available {
            self.spill(bytes);
            return;
        }
        let end = self.used + bytes.len();
        self.buffer[self.used..end].copy_from_slice(bytes);
        self.used = end;
    }

    fn spill(&mut self, bytes: &[u8]) {
        let hasher = self.hasher.get_or_insert_with(Hasher::new);
        if bytes.len() >= BLOCK {
            hasher.update(&self.buffer[..self.used]).update(bytes);
            self.used = 0;
            return;
        }
        let (head, rest) = bytes.split_at(BLOCK - self.used);
        self.buffer[self.used..].copy_from_slice(head);
        hasher.update(&self.buffer);
        self.buffer[..rest.len()].copy_from_slice(rest);
        self.used = rest.len();
    }

    fn finish(&mut self) -> [u8; 32] {
        let tail = &self.buffer[..self.used];
        match &mut self.hasher {
            Some(hasher) => hasher.update(tail).finalize().into(),
            None => blake3::hash(tail).into(),
        }
    }
}
