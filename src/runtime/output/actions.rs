use crate::limits::Run;
use crate::size::Budget;
use crate::{Command, Error, Event, Matched, Update};

use super::record::{Emit, Invoke};
use super::slot::Slot;

/// Only the selected record and the output slots of its actions are accessible.
pub(in crate::runtime) struct Actions<'a> {
    pub(super) matched: &'a Matched,
    pub(super) events: &'a mut Vec<Event>,
    pub(super) updates: &'a mut Vec<Update>,
    pub(super) commands: &'a mut Vec<Command>,
    pub(super) staged: &'a mut Budget,
    pub(super) limits: &'a Run,
}

impl Actions<'_> {
    pub(in crate::runtime) fn update(&mut self) -> Result<Slot<'_, Update>, Error> {
        Slot::new(
            self.updates,
            self.staged,
            self.limits.max_updates,
            "updates",
        )
    }

    pub(in crate::runtime) fn event<'a>(
        &'a mut self,
        name: &'a str,
    ) -> Result<(Slot<'a, Event>, Emit<'a>), Error> {
        let slot = Slot::new(self.events, self.staged, self.limits.max_events, "events")?;
        Ok((slot, Emit::new(name, self.matched)))
    }

    pub(in crate::runtime) fn command<'a>(
        &'a mut self,
        name: &'a str,
    ) -> Result<(Slot<'a, Command>, Invoke<'a>), Error> {
        let slot = Slot::new(
            self.commands,
            self.staged,
            self.limits.max_commands,
            "commands",
        )?;
        Ok((slot, Invoke::new(name, self.matched)))
    }
}
