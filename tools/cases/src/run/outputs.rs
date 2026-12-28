use std::cell::OnceCell;
use std::collections::HashMap;

use rules::{Decision, Engine, inspect::Action};

use crate::Result;
use crate::diff::{Diff, rows};
use crate::suite::{Checks, Matches};

// A successful decision has one update per assignment in selected hit order.
// Build the counts only when a difference actually needs an owner.
pub(super) type Owners = OnceCell<HashMap<String, usize>>;

fn owner<'a>(
    owners: &Owners,
    engine: &Engine,
    decision: &'a Decision,
    mut index: usize,
) -> Option<&'a str> {
    let counts = owners.get_or_init(|| {
        engine
            .inspect()
            .rules
            .into_iter()
            .map(|rule| {
                let count = rule
                    .actions
                    .iter()
                    .filter(|a| matches!(a, Action::Assign { .. }))
                    .count();
                (rule.id.to_owned(), count)
            })
            .collect()
    });
    for hit in &decision.matched {
        let count = *counts.get(&hit.rule_id)?;
        if index < count {
            return Some(&hit.rule_id);
        }
        index -= count;
    }
    None
}

pub(super) fn compare(
    want: &Checks,
    got: &Decision,
    engine: &Engine,
    owners: &Owners,
) -> Result<Option<Diff>> {
    if let Some(matched) = &want.matched {
        let actual = &got.matched;
        let diff = match matched {
            Matches::Ids(ids) => {
                rows("matched", ids, actual.iter().map(|hit| &hit.rule_id), |i| {
                    actual
                        .get(i)
                        .map(|hit| &hit.rule_id)
                        .or_else(|| ids.get(i))
                        .map(String::as_str)
                })?
            }
            Matches::Full(expected) => rows("matched", expected, actual, |i| {
                actual
                    .get(i)
                    .or_else(|| expected.get(i))
                    .map(|m| m.rule_id.as_str())
            })?,
        };
        if diff.is_some() {
            return Ok(diff);
        }
    }
    if let Some(expected) = &want.updates
        && let Some(diff) = rows("updates", expected, &got.updates, |i| {
            owner(owners, engine, got, i)
        })?
    {
        return Ok(Some(diff));
    }
    if let Some(expected) = &want.events
        && let Some(diff) = rows("events", expected, &got.events, |i| {
            got.events
                .get(i)
                .or_else(|| expected.get(i))
                .map(|e| e.rule_id.as_str())
        })?
    {
        return Ok(Some(diff));
    }
    if let Some(expected) = &want.commands {
        return rows("commands", expected, &got.commands, |i| {
            got.commands
                .get(i)
                .or_else(|| expected.get(i))
                .map(|c| c.rule_id.as_str())
        });
    }
    Ok(None)
}
