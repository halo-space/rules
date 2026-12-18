use std::collections::HashMap;

use serde_json::Value;

use super::memory::Memory;
use crate::expression::Budget;
use crate::{Fact, Limits};

/// Live input and expression state for a single scan and its actions.
pub(crate) struct Context<'a> {
    pub(crate) memory: Memory,
    pub(super) budget: Budget,
    pub(super) payloads: &'a HashMap<String, Value>,
}

impl<'a> Context<'a> {
    pub(crate) fn new(
        facts: Vec<Fact>,
        limits: &Limits,
        payloads: &'a HashMap<String, Value>,
    ) -> Self {
        Self {
            memory: Memory::new(facts),
            budget: Budget::run(limits),
            payloads,
        }
    }
}
