use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

use crate::Stats;
use crate::limits::{Limits, resource_limit_error};
use crate::model::{Decision, Event, Fact, Invocation, Matched, UpdatedFact};

use super::memory::{FactHandle, Memory};
use crate::size::Budget;

#[derive(Debug)]
pub(crate) struct Context {
    memory: Memory,
    pub(super) calls: crate::expression::Calls,
    matched: Vec<Matched>,
    events: Vec<Event>,
    updates: Vec<UpdatedFact>,
    invocations: Vec<Invocation>,
    stats: Stats,
    staged: Budget,
    limits: Limits,
    payloads: Arc<HashMap<String, Value>>,
}

impl Context {
    pub(crate) fn new(
        facts: Vec<Fact>,
        limits: Limits,
        payloads: Arc<HashMap<String, Value>>,
    ) -> Self {
        Self {
            memory: Memory::new(facts),
            calls: crate::expression::Calls::new(&limits),
            matched: Vec::new(),
            events: Vec::new(),
            updates: Vec::new(),
            invocations: Vec::new(),
            stats: Stats::default(),
            staged: Budget::new("decision bytes", limits.max_decision_bytes),
            limits,
            payloads,
        }
    }

    pub(crate) fn payloads(&self) -> &HashMap<String, Value> {
        &self.payloads
    }

    pub(crate) fn fact_mut(&mut self, handle: FactHandle) -> Option<&mut Fact> {
        self.memory.fact_mut(handle)
    }

    pub(crate) const fn memory(&self) -> &Memory {
        &self.memory
    }

    pub(crate) fn push_matched(&mut self, matched: Matched) -> Result<(), crate::Error> {
        let count = checked_increment(self.matched.len(), usize::MAX, "selected hits")?;
        self.staged.charge(&matched)?;
        self.matched.push(matched);
        self.stats.selected_hits = count;
        Ok(())
    }

    pub(crate) fn record_action(&mut self) -> Result<(), crate::Error> {
        self.stats.actions = checked_increment(self.stats.actions, usize::MAX, "actions")?;
        Ok(())
    }

    pub(crate) fn set_match_stats(
        &mut self,
        rules: usize,
        patterns: usize,
        hits: usize,
        visits: usize,
        bindings: usize,
    ) {
        self.stats.rules = rules;
        self.stats.patterns = patterns;
        self.stats.hits = hits;
        self.stats.visits = visits;
        self.stats.bindings = bindings;
    }

    pub(crate) fn push_event(&mut self, event: Event) -> Result<(), crate::Error> {
        let count = checked_increment(self.events.len(), self.limits.max_events, "events")?;
        self.staged.charge(&event)?;
        self.events.push(event);
        self.stats.events = count;
        Ok(())
    }

    pub(crate) fn push_update(&mut self, update: UpdatedFact) -> Result<(), crate::Error> {
        let count = checked_increment(self.updates.len(), self.limits.max_updates, "updates")?;
        self.staged.charge(&update)?;
        self.updates.push(update);
        self.stats.updates = count;
        Ok(())
    }

    pub(crate) fn push_invocation(&mut self, invocation: Invocation) -> Result<(), crate::Error> {
        let count =
            checked_increment(self.invocations.len(), self.limits.max_commands, "commands")?;
        self.staged.charge(&invocation)?;
        self.invocations.push(invocation);
        self.stats.commands = count;
        Ok(())
    }

    pub(crate) fn into_decision(
        self,
        id: String,
        version: Option<String>,
    ) -> Result<Decision, crate::Error> {
        let decision = Decision::from_parts(
            id,
            version,
            self.matched,
            self.events,
            self.updates,
            self.invocations,
            self.memory.into_facts(),
            self.stats,
        );
        // Final facts can shrink during assign. Include them and JSON framing
        // once all writes are complete, without double charging staged items.
        Budget::new("decision bytes", self.limits.max_decision_bytes).charge(&decision)?;
        Ok(decision)
    }
}

fn checked_increment(
    current: usize,
    maximum: usize,
    resource: &str,
) -> Result<usize, crate::Error> {
    let attempted = current
        .checked_add(1)
        .ok_or_else(|| resource_limit_error(resource, maximum, usize::MAX))?;
    if attempted > maximum {
        return Err(resource_limit_error(resource, maximum, attempted));
    }
    Ok(attempted)
}

#[cfg(test)]
mod tests {
    use super::checked_increment;
    use crate::ErrorCode;

    #[test]
    fn counter_overflow_returns_resource_error() {
        let error = checked_increment(usize::MAX, usize::MAX, "events")
            .expect_err("counter overflow should be rejected");

        assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    }

    #[test]
    fn counter_limit_is_checked_before_mutation() {
        let error = checked_increment(1, 1, "updates")
            .expect_err("one past the counter limit should be rejected");

        assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    }
}
