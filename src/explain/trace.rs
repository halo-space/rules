use super::{Failure, Pattern, Reason, Report, Rule, Step};
use crate::model::{Plan, compiled};
use crate::{Decision, Mode, Policy};

pub(crate) struct Trace<'a> {
    policy: Policy,
    disabled: std::iter::Peekable<std::slice::Iter<'a, compiled::Disabled>>,
    rules: Vec<Rule<'a>>,
    interrupted: Option<Step>,
}

impl<'a> Trace<'a> {
    pub(crate) fn new(plan: &'a Plan) -> Self {
        Self {
            policy: plan.policy(),
            disabled: plan.disabled().iter().peekable(),
            interrupted: None,
            rules: Vec::new(),
        }
    }

    /// Enabled and disabled declarations are both in source order. Merge
    /// at the point of use so rejected inputs allocate no per-rule rows.
    pub(crate) fn begin(&mut self, rule: &'a compiled::Rule) {
        while let Some(off) = self.disabled.next_if(|off| off.index < rule.sequence) {
            self.rules.push(Rule::disabled(off));
        }
        debug_assert_eq!(self.rules.len(), rule.sequence);
        self.rules.push(Rule {
            id: &rule.id,
            index: rule.sequence,
            rank: rule.rank,
            // Bound the initial allocation when an early pattern can stop the rule.
            patterns: Vec::with_capacity(rule.when.len().min(4)),
            hits: 0,
            selected: 0,
            reason: None,
        });
    }

    pub(crate) fn rule(&mut self, index: usize) -> &mut Rule<'a> {
        &mut self.rules[index]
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
        self.rules.extend(self.disabled.map(Rule::disabled));
        Report {
            decision,
            policy: self.policy,
            rules: self.rules,
        }
    }
}

impl<'a> Rule<'a> {
    fn disabled(rule: &'a compiled::Disabled) -> Self {
        Self {
            id: &rule.id,
            index: rule.index,
            rank: rule.rank,
            patterns: Vec::new(),
            hits: 0,
            selected: 0,
            reason: Some(Reason::Disabled),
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
        if bindings == 0 {
            self.reason = Some(match pattern.mode {
                Mode::Not => Reason::Excluded,
                _ if candidates == 0 => Reason::NoFacts,
                _ => Reason::NoMatch,
            });
        }
    }
}
