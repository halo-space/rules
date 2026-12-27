use crate::json::record;

record! {
    /// Deterministic counters collected during one rule execution.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct Stats {
        /// Number of enabled rules considered by the matcher.
        pub rules: usize,
        /// Declared patterns in enabled rules, including stages skipped after an empty match.
        /// See [`crate::explain::Report::reached`] for the executed stage count.
        pub patterns: usize,
        /// Candidate visits during index construction and matching, including fallback scans.
        pub visits: usize,
        /// Sum of each reached pattern's output, including retained quantified bindings.
        pub bindings: usize,
        /// Number of hits produced before hit policy filtering.
        pub hits: usize,
        /// Post-policy hit count, equal to the length of [`Decision::matched`](crate::Decision::matched).
        pub selected: usize,
        /// Number of actions completed successfully.
        pub actions: usize,
        /// Number of events produced.
        pub events: usize,
        /// Number of entries in [`Decision::commands`](crate::Decision::commands).
        pub commands: usize,
        /// Number of fact updates recorded.
        pub updates: usize,
    }
}
