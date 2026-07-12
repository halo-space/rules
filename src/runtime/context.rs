use crate::model::{Decision, Event, Fact, Invocation, Matched, UpdatedFact};

use super::memory::{FactHandle, Memory};

#[derive(Debug)]
pub(crate) struct Context {
    memory: Memory,
    matched: Vec<Matched>,
    events: Vec<Event>,
    updated_facts: Vec<UpdatedFact>,
    invocations: Vec<Invocation>,
}

impl Context {
    pub(crate) fn new(facts: Vec<Fact>) -> Self {
        Self {
            memory: Memory::new(facts),
            matched: Vec::new(),
            events: Vec::new(),
            updated_facts: Vec::new(),
            invocations: Vec::new(),
        }
    }

    pub(crate) fn fact_mut(&mut self, handle: FactHandle) -> Option<&mut Fact> {
        self.memory.fact_mut(handle)
    }

    pub(crate) const fn memory(&self) -> &Memory {
        &self.memory
    }

    pub(crate) fn push_matched(&mut self, matched: Matched) {
        self.matched.push(matched);
    }

    pub(crate) fn push_event(&mut self, event: Event) {
        self.events.push(event);
    }

    pub(crate) fn push_updated_fact(&mut self, updated_fact: UpdatedFact) {
        self.updated_facts.push(updated_fact);
    }

    pub(crate) fn push_invocation(&mut self, invocation: Invocation) {
        self.invocations.push(invocation);
    }

    pub(crate) fn into_decision(self, id: String, version: Option<String>) -> Decision {
        Decision::from_parts(
            id,
            version,
            self.matched,
            self.events,
            self.updated_facts,
            self.invocations,
            self.memory.into_facts(),
        )
    }
}
