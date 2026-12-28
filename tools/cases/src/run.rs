//! Compile the suite once and consume fresh facts for every runtime case.
mod error;
mod outputs;
#[cfg(test)]
mod tests;

use serde::Serialize;

use crate::Result;
use crate::diff::Diff;
use crate::suite::{Expect, Stage, Suite};
use outputs::Owners;

#[derive(Serialize)]
pub struct Report {
    passed: usize,
    pub failed: usize,
    cases: Vec<Row>,
}

#[derive(Serialize)]
struct Row {
    name: String,
    passed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    diff: Option<Diff>,
}

pub fn check(source: &str, suite: Suite) -> Result<Report> {
    let plan = suite.compiler.compile(source);
    let owners = Owners::default();
    let mut cases = Vec::with_capacity(suite.cases.len());
    for case in suite.cases {
        let diff = match (&plan, &case.expect) {
            (Err(err), expect) => error::compare(expect, Stage::Compile, err),
            (Ok(_), Expect::Error(want)) if want.stage == Stage::Compile => {
                Some(error::success(want))
            }
            (Ok(engine), expect) => match engine.execute(case.facts) {
                Err(err) => error::compare(expect, Stage::Run, &err),
                Ok(decision) => match expect {
                    Expect::Error(want) => Some(error::success(want)),
                    Expect::Outputs(expected) => {
                        outputs::compare(expected, &decision, engine, &owners)?
                    }
                },
            },
        };
        cases.push(Row {
            name: case.name,
            passed: diff.is_none(),
            diff,
        });
    }
    let failed = cases.iter().filter(|case| !case.passed).count();
    Ok(Report {
        passed: cases.len() - failed,
        failed,
        cases,
    })
}
