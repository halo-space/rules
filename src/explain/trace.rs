use super::{Failure, Pattern, Reason, Report, Rule, Step};
use crate::model::{Plan, compiled};
use crate::{Decision, Mode, Policy};

pub(crate) struct Trace<'a> {
    policy: Policy,
    rules: Vec<Rule<'a>>,
    interrupted: Option<Step>,
}

impl<'a> Trace<'a> {
    pub(crate) fn new(plan: &'a Plan) -> Self {
        let mut rules = Vec::with_capacity(plan.rules().len() + plan.disabled().len());
        rules.extend(
            plan.rules()
                .iter()
                .map(|r| Rule::new(&r.id, r.sequence, r.rank, None)),
        );
        if !plan.disabled().is_empty() {
            rules.extend(
                plan.disabled()
                    .iter()
                    .map(|r| Rule::new(&r.id, r.index, r.rank, Some(Reason::Disabled))),
            );
            rules.sort_unstable_by_key(|rule| rule.index);
        }

        Self {
            policy: plan.policy(),
            interrupted: None,
            rules,
        }
    }

    pub(crate) fn rule(&mut self, index: usize) -> &mut Rule<'a> {
        &mut self.rules[index]
    }

    pub(crate) fn select(&mut self, selected: impl Iterator<Item = usize>) {
        for index in selected {
            // Selection is a subset of the already bounded hit vector.
            self.rules[index].selected += 1;
        }
    }

    pub(crate) fn interrupt(&mut self, rule: usize, pattern: usize, candidates: usize) {
        self.interrupted = Some(Step {
            rule,
            pattern,
            candidates,
            bindings: None,
        });
    }

    pub(crate) fn fail(self, error: crate::Error) -> Failure {
        let mut steps = Vec::new();
        for rule in self.rules {
            for (pattern, row) in rule.patterns.into_iter().enumerate() {
                steps.push(Step {
                    rule: rule.index,
                    pattern,
                    candidates: row.candidates,
                    bindings: Some(row.bindings),
                });
            }
        }
        steps.extend(self.interrupted);
        Failure {
            error: Box::new(error),
            steps,
        }
    }

    pub(crate) fn finish(mut self, decision: Decision) -> Report<'a> {
        for rule in &mut self.rules {
            if rule.hits > rule.selected {
                rule.reason = Some(Reason::Policy);
            }
        }
        Report {
            decision,
            policy: self.policy,
            rules: self.rules,
        }
    }
}

impl<'a> Rule<'a> {
    fn new(id: &'a str, index: usize, rank: i32, reason: Option<Reason>) -> Self {
        Self {
            id,
            index,
            rank,
            patterns: Vec::new(),
            hits: 0,
            selected: 0,
            reason,
        }
    }

    pub(crate) fn record(
        &mut self,
        pattern: &'a compiled::Pattern,
        candidates: usize,
        bindings: usize,
    ) {
        self.patterns.push(Pattern {
            fact_type: &pattern.fact_type,
            binding: &pattern.binding,
            mode: pattern.mode,
            candidates,
            bindings,
        });
        self.hits = bindings;
        if bindings == 0 {
            self.reason = Some(match pattern.mode {
                Mode::Not => Reason::Excluded,
                _ if candidates == 0 => Reason::NoFacts,
                _ => Reason::NoMatch,
            });
        }
    }
}
