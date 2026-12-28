//! Optional compile-time field checks and static plan dependencies. No fact, literal or prepared payload values are exposed.

pub(crate) mod check;
mod fields;

pub use crate::model::compiled::Disabled;
pub use crate::model::deps::{Binding, Deps};
pub use fields::{Fields, Type};

use serde::Serialize;

use crate::model::{self, compiled};
use crate::{Mode, Policy};

/// Enabled rules and declarations retain source order and original rule indices.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Plan<'a> {
    pub id: &'a str,
    pub version: Option<&'a str>,
    pub policy: Policy,
    pub payloads: &'a [Binding],
    pub rules: Vec<Rule<'a>>,
    pub disabled: &'a [Disabled],
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Rule<'a> {
    pub id: &'a str,
    pub index: usize,
    pub rank: i32,
    pub vars: Vec<Binding>,
    pub patterns: Vec<Pattern<'a>>,
    pub actions: Vec<Action<'a>>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Pattern<'a> {
    #[serde(rename = "type")]
    pub fact_type: &'a str,
    #[serde(rename = "as")]
    pub binding: &'a str,
    pub mode: Mode,
    pub deps: Deps,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action<'a> {
    Assign { target: &'a str, deps: Deps },
    Event { name: &'a str, deps: Deps },
    Invoke { name: &'a str, deps: Deps },
}

pub(crate) fn plan(plan: &model::Plan) -> Plan<'_> {
    Plan {
        id: plan.id(),
        version: plan.version(),
        policy: plan.policy(),
        payloads: plan.declarations(),
        rules: plan.rules().iter().map(rule).collect(),
        disabled: plan.disabled(),
    }
}

fn rule(rule: &compiled::Rule) -> Rule<'_> {
    Rule {
        id: &rule.id,
        index: rule.sequence,
        rank: rule.rank,
        vars: rule
            .vars
            .iter()
            .flat_map(|vars| vars.declarations())
            .map(|var| Binding {
                name: var.name.to_string(),
                deps: Deps::expression(&var.value),
            })
            .collect(),
        patterns: rule
            .when
            .iter()
            .map(|pattern| Pattern {
                fact_type: &pattern.fact_type,
                binding: &pattern.binding,
                mode: pattern.mode,
                deps: Deps::condition(pattern.condition.as_ref()),
            })
            .collect(),
        actions: rule.actions.iter().map(action).collect(),
    }
}

fn action(action: &compiled::Action) -> Action<'_> {
    match action {
        compiled::Action::Assign { target, value } => Action::Assign {
            target: &target.path,
            deps: Deps::expression(value),
        },
        compiled::Action::Event { event, payload } => Action::Event {
            name: event,
            deps: Deps::fields(payload),
        },
        compiled::Action::Invoke { name, args } => Action::Invoke {
            name,
            deps: Deps::fields(args),
        },
    }
}
