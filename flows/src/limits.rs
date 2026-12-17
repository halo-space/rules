use crate::error::{Error, limit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum UTF-8 bytes accepted in one JSON flow definition.
    pub max_definition_bytes: usize,
    /// Maximum serialized UTF-8 bytes in one message payload and metadata.
    pub max_message_bytes: usize,
    /// Total bytes of queued, joining and completed messages. A parallel
    /// group has a separate allowance of this size for returned outcomes.
    pub max_buffer_bytes: usize,
    pub max_nodes: usize,
    pub max_edges: usize,
    pub max_pending: usize,
    /// Maximum simultaneous component calls or independent batch items.
    pub max_concurrency: usize,
    pub max_steps: usize,
    pub max_completions: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_definition_bytes: 4 * 1024 * 1024,
            max_message_bytes: 4 * 1024 * 1024,
            max_buffer_bytes: 32 * 1024 * 1024,
            max_nodes: 1_024,
            max_edges: 4_096,
            max_pending: 10_000,
            max_concurrency: 16,
            max_steps: 100_000,
            max_completions: 10_000,
        }
    }
}

pub(crate) fn check(name: &str, max: usize, actual: usize) -> Result<(), Error> {
    if actual > max {
        return Err(limit(name, max, actual));
    }
    Ok(())
}

pub(crate) fn checked_add(
    name: &str,
    current: usize,
    added: usize,
    max: usize,
) -> Result<usize, Error> {
    let actual = current
        .checked_add(added)
        .ok_or_else(|| limit(name, max, usize::MAX))?;
    check(name, max, actual)?;
    Ok(actual)
}
