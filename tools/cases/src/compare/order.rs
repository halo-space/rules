//! Pair equal identities by occurrence. An insertion does not move the
//! common rows relative to each other.
use std::collections::HashMap;
use std::hash::Hash;

use serde::Serialize;

use super::changes::Changes;
use crate::Result;

#[derive(Serialize)]
struct Position<'a, T> {
    index: usize,
    row: &'a T,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Channel {
    Hits,
    Selected,
    Actions,
}

enum Pair {
    Added(usize),
    Removed(usize),
    Both { old: usize, new: usize, moved: bool },
}

fn align<T: Eq + Hash>(old: &[T], new: &[T]) -> Vec<Pair> {
    let mut positions = HashMap::<&T, Vec<usize>>::new();
    for (i, key) in new.iter().enumerate().rev() {
        positions.entry(key).or_default().push(i);
    }
    let mut matched = vec![false; new.len()];
    let mut pairs = Vec::with_capacity(old.len().max(new.len()));
    for (i, key) in old.iter().enumerate() {
        if let Some(j) = positions.get_mut(key).and_then(Vec::pop) {
            matched[j] = true;
            pairs.push(Pair::Both {
                old: i,
                new: j,
                moved: false,
            });
        } else {
            pairs.push(Pair::Removed(i));
        }
    }
    let mut common = matched
        .iter()
        .enumerate()
        .filter_map(|(i, &found)| found.then_some(i));
    for pair in &mut pairs {
        if let Pair::Both { new, moved, .. } = pair {
            *moved = common.next() != Some(*new);
        }
    }
    for (i, found) in matched.into_iter().enumerate() {
        if !found {
            pairs.push(Pair::Added(i));
        }
    }
    pairs
}

/// Retain aligned selections for action identity and aligned actions for values.
pub(super) fn compare<T: Eq + Hash + Serialize>(
    changes: &mut Changes<'_>,
    channel: Channel,
    old: &[T],
    new: &[T],
    rule: impl Fn(&T) -> &str,
) -> Result<Vec<(usize, usize)>> {
    changes.channel();
    let name = match channel {
        Channel::Hits => "hits",
        Channel::Selected => "selected",
        Channel::Actions => "actions",
    };
    let mut common = Vec::new();
    if old == new {
        if channel != Channel::Hits {
            common.extend((0..old.len()).map(|i| (i, i)));
        }
        return Ok(common);
    }
    for pair in align(old, new) {
        match pair {
            Pair::Removed(i) => {
                let row = &old[i];
                changes.record(&format!("{name}[{i}]"), Some(rule(row)), Some(row), None)?;
            }
            Pair::Added(j) => {
                let row = &new[j];
                changes.record(&format!("{name}[{j}]"), Some(rule(row)), None, Some(row))?;
            }
            Pair::Both {
                old: i,
                new: j,
                moved,
            } => {
                if channel != Channel::Hits {
                    common.push((i, j));
                }
                if channel != Channel::Hits && moved && i != j {
                    let row = &new[j];
                    changes.record(
                        &format!("{name}[{j}]"),
                        Some(rule(row)),
                        Some(&Position { index: i, row }),
                        Some(&Position { index: j, row }),
                    )?;
                }
            }
        }
    }
    Ok(common)
}
