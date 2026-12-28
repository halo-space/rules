//! Aggregate one explanation at a time. Failed runs never supply a decision.
mod pattern;
mod rule;
mod shadow;
#[cfg(test)]
mod tests;

use serde::Serialize;

use crate::Result;
use crate::diagnostic::Diagnostic;
use crate::suite::{Stage, Suite};
use rule::{Rule, Summary};

const MAX_ERRORS: usize = 32;

#[derive(Serialize)]
pub struct Report {
    policy: rules::Policy,
    cases: Cases,
    summary: Summary,
    rules: Vec<Rule>,
    errors: Vec<Failure>,
    omitted: usize,
}

#[derive(Default, Serialize)]
struct Cases {
    total: usize,
    succeeded: usize,
    failed: usize,
}

#[derive(Serialize)]
struct Failure {
    name: String,
    error: Diagnostic,
}

impl Report {
    pub fn complete(&self) -> bool {
        self.cases.failed == 0
    }
}

pub fn run(source: &str, suite: Suite<()>) -> Result<Report> {
    let engine = suite.compiler.compile(source)?;
    let plan = engine.inspect();
    let policy = plan.policy;
    let mut rules = rule::declarations(plan);
    let mut cases = Cases {
        total: suite.cases.len(),
        ..Cases::default()
    };
    let mut errors = Vec::new();
    for case in suite.cases {
        match engine.explain(case.facts) {
            Ok(report) => {
                cases.succeeded += 1;
                let example = shadow::example(&case.name, &report);
                for row in report.rules {
                    rules[row.index].record(&row, example.as_ref());
                }
            }
            Err(failure) => {
                cases.failed += 1;
                for step in failure.steps {
                    rules[step.rule].failed(step);
                }
                if errors.len() < MAX_ERRORS {
                    errors.push(Failure {
                        name: case.name,
                        error: Diagnostic::new(Stage::Run, &failure.error.info()),
                    });
                }
            }
        }
    }
    Ok(Report {
        policy,
        omitted: cases.failed - errors.len(),
        cases,
        summary: Summary::from_rules(&rules),
        rules,
        errors,
    })
}
