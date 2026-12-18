//! Per-rule outcomes from a single execution.

use serde::Serialize;

mod failure;
mod trace;
use crate::{Decision, Mode, Policy};
pub use failure::{Failure, Step};
pub(crate) use trace::Trace;

/// A normal decision and a bounded explanation in declaration order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report<'a> {
    pub decision: Decision,
    pub policy: Policy,
    pub rules: Vec<Rule<'a>>,
}

impl Report<'_> {
    /// Number of pattern stages actually reached across enabled rules.
    #[must_use]
    pub fn reached(&self) -> usize {
        self.rules.iter().map(|rule| rule.patterns.len()).sum()
    }
}

/// The last reached pattern identifies where matching stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rule<'a> {
    pub id: &'a str,
    pub index: usize,
    pub rank: i32,
    pub patterns: Vec<Pattern<'a>>,
    /// Bindings before policy selection.
    pub hits: usize,
    /// Bindings that reached action execution.
    pub selected: usize,
    /// Why some or all potential hits were skipped.
    pub reason: Option<Reason>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pattern<'a> {
    #[serde(rename = "type")]
    pub fact_type: &'a str,
    #[serde(rename = "as")]
    pub binding: &'a str,
    pub mode: Mode,
    /// All facts of the requested type, before any index lookup.
    pub candidates: usize,
    /// Surviving bindings after this pattern.
    pub bindings: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Disabled,
    NoFacts,
    NoMatch,
    /// A matching candidate blocked a negative pattern.
    Excluded,
    /// The policy discarded at least one hit, possibly from a selected rule.
    Policy,
}
