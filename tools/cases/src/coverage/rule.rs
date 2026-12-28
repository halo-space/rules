//! Source indexes include disabled declarations. A case can contribute many
//! bindings but at most one observation to each rule or pattern counter.
use std::rc::Rc;

use rules::{Mode, explain, inspect};
use serde::Serialize;

use super::{pattern::Pattern, shadow};

#[derive(Serialize)]
pub(super) struct Rule {
    index: usize,
    id: String,
    rank: i32,
    status: Status,
    #[serde(flatten)]
    counts: Counts,
    #[serde(skip_serializing_if = "Option::is_none")]
    shadow: Option<shadow::Shadow>,
    patterns: Vec<Pattern>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Disabled,
    Unreached,
    Unmatched,
    Unselected,
    Executed,
}

#[derive(Default, Serialize)]
struct Counts {
    tested: usize,
    matched: usize,
    executed: usize,
    // A 32 MiB suite can exceed 32-bit totals at 100,000 hits per case.
    hits: u64,
    selected: u64,
}

pub(super) fn declarations(plan: inspect::Plan<'_>) -> Vec<Rule> {
    let enabled = plan.rules.into_iter().map(|row| Rule {
        index: row.index,
        rank: row.rank,
        shadow: None,
        id: row.id.to_owned(),
        status: Status::Unreached,
        counts: Counts::default(),
        patterns: row.patterns.into_iter().map(Pattern::from).collect(),
    });
    let disabled = plan.disabled.iter().map(|row| Rule {
        index: row.index,
        rank: row.rank,
        shadow: None,
        id: row.id.clone(),
        status: Status::Disabled,
        counts: Counts::default(),
        patterns: Vec::new(),
    });
    let mut rows: Vec<_> = enabled.chain(disabled).collect();
    rows.sort_unstable_by_key(|row| row.index);
    rows
}

impl Rule {
    pub fn record(&mut self, row: &explain::Rule<'_>, example: Option<&Rc<shadow::Example>>) {
        let Some(first) = row.patterns.first() else {
            return;
        };
        for (pattern, step) in self.patterns.iter_mut().zip(&row.patterns) {
            pattern.record(step);
        }
        // An absent type exercises a negative pattern, but cannot exercise
        // the first positive or existential predicate.
        match first.mode {
            Mode::One | Mode::Exists if first.candidates == 0 => return,
            Mode::One | Mode::Exists | Mode::Not => {}
        }
        let counts = &mut self.counts;
        counts.tested += 1;
        counts.matched += usize::from(row.hits > 0);
        counts.executed += usize::from(row.selected > 0);
        counts.hits += row.hits as u64;
        counts.selected += row.selected as u64;
        shadow::record(&mut self.shadow, row, example, counts.executed);
        self.status = if counts.executed > 0 {
            Status::Executed
        } else if counts.matched > 0 {
            Status::Unselected
        } else {
            Status::Unmatched
        };
    }

    pub fn failed(&mut self, step: explain::Step) {
        self.patterns[step.pattern].failed(step);
    }
}

#[derive(Default, Serialize)]
pub(super) struct Summary {
    enabled: usize,
    disabled: usize,
    unreached: usize,
    unmatched: usize,
    unselected: usize,
    executed: usize,
}

impl Summary {
    pub fn from_rules(rules: &[Rule]) -> Self {
        let mut summary = Self::default();
        for row in rules {
            match row.status {
                Status::Disabled => summary.disabled += 1,
                Status::Unreached => summary.unreached += 1,
                Status::Unmatched => summary.unmatched += 1,
                Status::Unselected => summary.unselected += 1,
                Status::Executed => summary.executed += 1,
            }
        }
        summary.enabled = rules.len() - summary.disabled;
        summary
    }
}
