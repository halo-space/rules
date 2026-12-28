//! Associate each completed action with the item it committed to the decision.
use rules::Decision;
use serde::Serialize;

use super::trace::{Op, Step};
use crate::Result;

#[derive(Serialize, PartialEq)]
#[serde(untagged)]
pub(super) enum Record<'a> {
    Update(&'a rules::Update),
    Event(&'a rules::Event),
    Command(&'a rules::Command),
}

pub(super) fn ordered<'a>(steps: &[Step<'_>], decision: &'a Decision) -> Result<Vec<Record<'a>>> {
    let mut updates = decision.updates.iter();
    let mut events = decision.events.iter();
    let mut commands = decision.commands.iter();
    let mut records = Vec::with_capacity(steps.len());
    for step in steps {
        let record = match step.op {
            Op::Assign { .. } => updates.next().map(Record::Update),
            Op::Event { .. } => events.next().map(Record::Event),
            Op::Invoke { .. } => commands.next().map(Record::Command),
        };
        records.push(record.ok_or("missing action result")?);
    }
    if updates.len() + events.len() + commands.len() != 0 {
        return Err("unattributed action result".into());
    }
    Ok(records)
}
