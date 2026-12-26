/// Limits enforced when running a plan or admitting batch items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// Maximum serialized UTF-8 bytes in one message payload and metadata.
    pub max_message_bytes: usize,
    /// Compact JSON bytes in one nonempty variable map, including keys.
    /// Empty maps cost zero. Defaults to 1 MiB per input, independent of messages.
    pub max_vars_bytes: usize,
    /// Total bytes of queued, joining and completed messages. A parallel
    /// group has a separate allowance of this size for returned outcomes.
    pub max_buffer_bytes: usize,
    /// Compact JSON bytes of the entire returned Output, including names,
    /// routes, messages, framing and final statistics. Defaults to 32 MiB.
    pub max_output_bytes: usize,
    /// Queued and waiting branches per run.
    pub max_pending: usize,
    /// Maximum simultaneous component calls or independent batch items.
    pub max_concurrency: usize,
    /// Component invocations per run.
    pub max_steps: usize,
    /// Completed messages retained per run.
    pub max_completions: usize,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            max_message_bytes: 4 * 1024 * 1024,
            max_vars_bytes: 1024 * 1024,
            max_buffer_bytes: 32 * 1024 * 1024,
            max_output_bytes: 32 * 1024 * 1024,
            max_pending: 10_000,
            max_concurrency: 16,
            max_steps: 100_000,
            max_completions: 10_000,
        }
    }
}
