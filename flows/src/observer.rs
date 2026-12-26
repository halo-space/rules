//! Borrowed call details supplied to [`crate::Observer`] for one run or a batch.

pub(super) mod hooks;

/// A component invocation. Steps start at one within each run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call<'a> {
    /// Zero-based input index in a batch. None for an individual run.
    pub item: Option<usize>,
    pub node: &'a str,
    pub step: usize,
}
