use crate::record;

record::named! {
    /// Deterministic counters collected during one Flow run.
    /// JSON requires exactly `steps`, `emits` and `completions`.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct Stats {
        /// Number of component executions.
        pub steps: usize,
        /// Number of route emissions produced by components.
        pub emits: usize,
        /// Number of terminal branch completions.
        pub completions: usize,
    }
}
