use super::r#match;
use crate::limits::Run;
use crate::model::{Matched, Plan};
use crate::size::Budget;
use crate::{Command, Decision, Error, Event, Fact, Stats, Update};

mod budget;

/// Collect complete results. Counts are derived from committed items at finish.
pub(super) struct Output<'a> {
    matched: Vec<Matched>,
    events: Vec<Event>,
    updates: Vec<Update>,
    commands: Vec<Command>,
    staged: Budget,
    limits: &'a Run,
}

impl<'a> Output<'a> {
    pub(super) fn new(limits: &'a Run) -> Self {
        Self {
            matched: Vec::new(),
            events: Vec::new(),
            updates: Vec::new(),
            commands: Vec::new(),
            staged: Budget::new("decision bytes", limits.max_decision_bytes),
            limits,
        }
    }

    /// Reserve the envelope on a copy. Charge the real output once at commit.
    pub(super) fn preview(&self, envelope: &impl serde::Serialize) -> Result<Budget, Error> {
        let mut remaining = self.staged;
        remaining.charge(envelope)?;
        Ok(remaining)
    }

    pub(super) fn selected(&mut self, item: Matched) -> Result<(), Error> {
        budget::push(
            &mut self.staged,
            &mut self.matched,
            item,
            usize::MAX,
            "selected hits",
        )
    }

    pub(super) fn event(&mut self, item: Event) -> Result<(), Error> {
        budget::push(
            &mut self.staged,
            &mut self.events,
            item,
            self.limits.max_events,
            "events",
        )
    }

    pub(super) fn update(&mut self, item: Update) -> Result<(), Error> {
        budget::push(
            &mut self.staged,
            &mut self.updates,
            item,
            self.limits.max_updates,
            "updates",
        )
    }

    pub(super) fn command(&mut self, item: Command) -> Result<(), Error> {
        budget::push(
            &mut self.staged,
            &mut self.commands,
            item,
            self.limits.max_commands,
            "commands",
        )
    }

    pub(super) fn finish(
        self,
        plan: &Plan,
        facts: Vec<Fact>,
        scan: r#match::Stats,
        hits: usize,
    ) -> Result<Decision, Error> {
        // Every successful assign, event or invoke commits exactly one item.
        let actions = self
            .updates
            .len()
            .checked_add(self.events.len())
            .and_then(|n| n.checked_add(self.commands.len()))
            .ok_or_else(|| {
                crate::limits::resource_limit_error("actions", usize::MAX, usize::MAX)
            })?;
        let stats = Stats {
            rules: plan.rules().len(),
            patterns: plan.patterns(),
            visits: scan.visits,
            bindings: scan.bindings,
            hits,
            selected: self.matched.len(),
            actions,
            events: self.events.len(),
            commands: self.commands.len(),
            updates: self.updates.len(),
        };
        let decision = Decision {
            id: plan.id().to_owned(),
            version: plan.version().map(ToOwned::to_owned),
            matched: self.matched,
            events: self.events,
            updates: self.updates,
            commands: self.commands,
            facts,
            stats,
        };
        // Assignments can shrink facts. Check JSON framing and final facts only now.
        Budget::new("decision bytes", self.limits.max_decision_bytes).charge(&decision)?;
        Ok(decision)
    }
}
