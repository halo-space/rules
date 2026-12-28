//! A replay is a comparison, independent of the assertion verdict.
mod changes;
mod order;
mod outputs;
mod records;
#[cfg(test)]
mod tests;
mod trace;

use rules::{Decision, Engine, Fact, error::Info};
use serde::Serialize;

use crate::Result;
use crate::diagnostic::Diagnostic;
use crate::suite::{Stage, Suite};
use changes::Changes;
use trace::{Capture, Index, Trace};

#[derive(Serialize)]
pub struct Report {
    pub changed: usize,
    unchanged: usize,
    cases: Vec<Row>,
}

#[derive(Serialize)]
struct Row {
    name: String,
    before: Summary,
    after: Summary,
    #[serde(flatten)]
    changes: Changes,
}

#[derive(Serialize)]
struct Summary {
    hits: Option<usize>,
    selected: Option<usize>,
    actions: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Diagnostic>,
}

#[derive(Serialize)]
struct Failure {
    stage: Stage,
    #[serde(flatten)]
    info: Info,
}

struct Sample<'a> {
    trace: Trace<'a>,
    outcome: std::result::Result<Decision, Failure>,
}

impl Sample<'_> {
    fn summary(&self) -> Summary {
        Summary {
            hits: self.trace.hits.as_ref().map(Vec::len),
            selected: self.trace.selected.as_ref().map(Vec::len),
            actions: self
                .trace
                .selected
                .as_ref()
                .map(|_| self.trace.actions.len()),
            error: self
                .outcome
                .as_ref()
                .err()
                .map(|failure| Diagnostic::new(failure.stage, &failure.info)),
        }
    }
}

enum Plan<'a> {
    Ready(&'a Engine, Index<'a>),
    Failed(&'a rules::Error),
}

impl<'a> Plan<'a> {
    fn new(compiled: &'a std::result::Result<Engine, rules::Error>) -> Self {
        match compiled {
            Ok(engine) => Self::Ready(engine, Index::new(engine)),
            Err(error) => Self::Failed(error),
        }
    }

    fn execute(&self, facts: Vec<Fact>) -> Result<Sample<'_>> {
        match self {
            Self::Failed(error) => Ok(Sample {
                trace: Trace::default(),
                outcome: Err(Failure {
                    stage: Stage::Compile,
                    info: error.info(),
                }),
            }),
            Self::Ready(engine, index) => {
                let mut capture = Capture::new(index);
                let outcome = engine
                    .execute_with_observer(facts, &mut capture)
                    .map_err(|error| Failure {
                        stage: Stage::Run,
                        info: error.info(),
                    });
                Ok(Sample {
                    trace: capture.finish()?,
                    outcome,
                })
            }
        }
    }
}

pub fn run(old: &str, new: &str, suite: Suite<()>) -> Result<Report> {
    let left = suite.compiler.compile(old);
    let right = suite.compiler.compile(new);
    let old = Plan::new(&left);
    let new = Plan::new(&right);
    let mut count = 0;
    let mut cases = Vec::with_capacity(suite.cases.len());
    for case in suite.cases {
        let before = old
            .execute(case.facts.clone())
            .map_err(|e| format!("{} (old): {e}", case.name))?;
        let after = new
            .execute(case.facts)
            .map_err(|e| format!("{} (new): {e}", case.name))?;
        let changes = outputs::compare(&before, &after)?;
        count += usize::from(changes.any());
        cases.push(Row {
            name: case.name,
            before: before.summary(),
            after: after.summary(),
            changes,
        });
    }
    Ok(Report {
        changed: count,
        unchanged: cases.len() - count,
        cases,
    })
}
