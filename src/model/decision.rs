use super::{Command, Event, Matched, Update};
use crate::json::record;
use crate::{Fact, Stats};

record! {
    /// The complete output of a successful rule execution.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Decision {
        pub id: String,
        pub version: Option<String>,
        pub matched: Vec<Matched>,
        pub events: Vec<Event>,
        pub updates: Vec<Update>,
        /// Ordered commands for the host to dispatch.
        pub commands: Vec<Command>,
        pub facts: Vec<Fact>,
        /// Deterministic counters collected during this execution.
        pub stats: Stats,
    }
}
