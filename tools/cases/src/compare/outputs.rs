//! Compare only completed stages. Rendered values and final facts require
//! two successful decisions. Failures can still have completed steps.

use super::{
    Sample,
    changes::Changes,
    order::{self, Channel},
    records,
    trace::{Hit, Step},
};

use crate::Result;

pub(super) fn compare(old: &Sample<'_>, new: &Sample<'_>) -> Result<Changes> {
    let mut changes = Changes::default();
    let (a, b) = (&old.trace, &new.trace);
    if let (Some(left), Some(right)) = (&a.hits, &b.hits) {
        order::compare(&mut changes, Channel::Hits, left, right, |hit| hit.rule_id);
    }
    if let (Some(left), Some(right)) = (&a.selected, &b.selected) {
        let pairs = actions(&mut changes, left, right, &a.actions, &b.actions);
        if let (Ok(left), Ok(right)) = (&old.outcome, &new.outcome) {
            let before = records::ordered(&a.actions, left)?;
            let after = records::ordered(&b.actions, right)?;
            for (i, j) in pairs {
                if before[i] == after[j] {
                    continue;
                }
                if !changes.admit() {
                    break;
                }
                changes.values(
                    &mut format!("actions[{j}]"),
                    Some(b.actions[j].rule_id),
                    Some(&serde_json::to_value(&before[i])?),
                    Some(&serde_json::to_value(&after[j])?),
                );
            }
        }
    }
    changes.channel();
    match (&old.outcome, &new.outcome) {
        (Ok(before), Ok(after)) => {
            // Assign cannot change input identity or order.
            for (i, (left, right)) in before.facts.iter().zip(&after.facts).enumerate() {
                if left.data != right.data {
                    changes.values(
                        &mut format!("facts[{i}].data"),
                        None,
                        Some(&left.data),
                        Some(&right.data),
                    );
                }
            }
        }
        (before, after) => {
            let left = before.as_ref().err();
            let right = after.as_ref().err();
            let rule = right.or(left).and_then(|f| f.info.rule_id());
            let a = left.map(serde_json::to_value).transpose()?;
            let b = right.map(serde_json::to_value).transpose()?;
            changes.values(&mut "error".to_owned(), rule, a.as_ref(), b.as_ref());
        }
    }
    Ok(changes)
}

// Align actions through their owning selection, even when several input
// facts match the same rule. Identical selections need no extra keys.
fn actions(
    changes: &mut Changes,
    left: &[Hit<'_>],
    right: &[Hit<'_>],
    old: &[Step<'_>],
    new: &[Step<'_>],
) -> Vec<(usize, usize)> {
    let remapped;
    let keyed = if left == right {
        new
    } else {
        let selected = order::compare(changes, Channel::Selected, left, right, |hit| hit.rule_id);
        // Common bindings use the old selection index on both sides. New
        // bindings get disjoint keys, even if they run the same rule.
        let mut keys = (left.len()..left.len() + right.len()).collect::<Vec<_>>();
        for (i, j) in selected {
            keys[j] = i;
        }
        remapped = new
            .iter()
            .copied()
            .map(|mut step| {
                step.hit = keys[step.hit];
                step
            })
            .collect::<Vec<_>>();
        &remapped
    };
    order::compare(changes, Channel::Actions, old, keyed, |step| step.rule_id)
}
