use crate::limits::Run;
use std::collections::HashMap;

use serde_json::Value;

use super::memory::Memory;
use crate::Fact;
use crate::expression::Budget;

/// Live input and expression state for a single scan and its actions.
pub(super) struct Context<'a> {
    pub(super) memory: Memory,
    pub(super) budget: Budget,
    pub(super) payloads: &'a HashMap<String, Value>,
}

impl<'a> Context<'a> {
    pub(super) fn new(
        facts: Vec<Fact>,
        limits: &Run,
        payloads: &'a HashMap<String, Value>,
    ) -> Self {
        Self {
            memory: Memory::new(facts),
            budget: Budget::run(limits),
            payloads,
        }
    }
}
