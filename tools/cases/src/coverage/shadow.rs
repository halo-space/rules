//! Evidence of competition in successful decisions only.
use std::rc::Rc;

use rules::{Policy, explain};
use serde::Serialize;

const MAX_WINNERS: usize = 8;
const MAX_NAME: usize = 120;

#[derive(Serialize)]
pub(super) struct Shadow {
    kind: Kind,
    cases: usize,
    hits: u64,
    higher: usize,
    earlier: usize,
    #[serde(serialize_with = "Example::serialize")]
    example: Rc<Example>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Full,
    Partial,
}

/// Ordered by displayed name, then by evidence for colliding truncated names.
#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Example {
    case: String,
    truncated: bool,
    by: Vec<usize>,
    omitted: usize,
    rank: i32,
}

/// Construct a single bounded example for every losing rule to share.
pub(super) fn example(name: &str, report: &explain::Report<'_>) -> Option<Rc<Example>> {
    match report.policy {
        Policy::All | Policy::Unique => return None,
        Policy::First | Policy::Priority => {}
    }
    if !report.rules.iter().any(suppressed) {
        return None;
    }
    let mut winners = report.rules.iter().filter(|r| r.selected > 0);
    let first = winners.next()?;
    let mut by = vec![first.index];
    by.extend(winners.by_ref().take(MAX_WINNERS - 1).map(|r| r.index));
    let end = name.floor_char_boundary(MAX_NAME);
    Some(Rc::new(Example {
        case: name[..end].to_owned(),
        truncated: end < name.len(),
        by,
        omitted: winners.count(),
        rank: first.rank,
    }))
}

fn suppressed(row: &explain::Rule<'_>) -> bool {
    row.hits > 0 && row.selected == 0
}

pub(super) fn record(
    shadow: &mut Option<Shadow>,
    row: &explain::Rule<'_>,
    example: Option<&Rc<Example>>,
    executed: usize,
) {
    if let Some(winner) = example
        && suppressed(row)
    {
        let summary = shadow.get_or_insert_with(|| Shadow {
            kind: Kind::Full,
            cases: 0,
            hits: 0,
            higher: 0,
            earlier: 0,
            example: Rc::clone(winner),
        });
        summary.cases += 1;
        summary.hits += row.hits as u64;
        if winner.rank > row.rank {
            summary.higher += 1;
        } else {
            // Only first can suppress an entire rule at the winning rank.
            summary.earlier += 1;
        }
        if winner < &summary.example {
            summary.example = Rc::clone(winner);
        }
    }
    if executed > 0
        && let Some(summary) = shadow
    {
        summary.kind = Kind::Partial;
    }
}
