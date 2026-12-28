//! Compile the suite once and consume fresh facts for every runtime case.
mod error;
mod outputs;
#[cfg(test)]
mod tests;

use std::io::Write;

use serde::Serialize;

use crate::Result;
use crate::diff::Diff;
use crate::report::{Mode, Report};
use crate::suite::{Expect, Stage, Suite};
use outputs::Owners;

#[derive(Serialize)]
struct Row<'a> {
    name: &'a str,
    passed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    diff: Option<Diff>,
}

pub fn check(source: &str, suite: Suite, out: impl Write) -> Result<bool> {
    let plan = suite.compiler.compile(source);
    let owners = Owners::default();
    let mut report = Report::new();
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
        let failed = diff.is_some();
        let row = Row {
            name: &case.name,
            passed: !failed,
            diff,
        };
        report.push(&case.name, |out| {
            serde_json::to_writer(out, &row)?;
            Ok(failed)
        })?;
    }
    report.finish(Mode::Check, out)
}
