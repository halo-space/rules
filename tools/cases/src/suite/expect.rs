use rules::error::{Code, Phase};
use rules::{Command, Event, Matched, Update};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Record;
use crate::Result;

pub enum Expect {
    Outputs(Checks),
    Error(Failure),
}

pub struct Checks {
    pub matched: Option<Matches>,
    pub updates: Option<Vec<Update>>,
    pub events: Option<Vec<Event>>,
    pub commands: Option<Vec<Command>>,
}

pub enum Matches {
    Ids(Vec<String>),
    Full(Vec<Matched>),
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Compile,
    Run,
}

pub struct Failure {
    pub stage: Stage,
    pub code: Code,
    pub rule_id: Option<String>,
    pub phase: Option<Phase>,
    pub path: Option<String>,
}

impl Failure {
    fn parse(mut input: Record) -> Result<Self> {
        // Serde's enum decoder also accepts {"variant": null}.
        for key in ["stage", "code", "phase"] {
            if input.get(key).is_some_and(|v| !v.is_string()) {
                return Err(format!("{}.{key}: expected a string", input.path).into());
            }
        }
        let failure = Self {
            stage: input.optional("stage")?.unwrap_or(Stage::Run),
            code: input.read("code")?,
            rule_id: input.optional("ruleId")?,
            phase: input.optional("phase")?,
            path: input.optional("path")?,
        };
        input.finish()?;
        Ok(failure)
    }
}

impl Expect {
    pub(super) fn parse(mut input: Record) -> Result<Self> {
        if input.is_empty() {
            return Err(format!("{}: expected at least one assertion", input.path).into());
        }
        let expect = if input.has("error") {
            Self::Error(Failure::parse(input.child("error")?)?)
        } else {
            let first = input
                .get("matched")
                .and_then(Value::as_array)
                .and_then(|a| a.first());
            let matched = if first.is_some_and(Value::is_string) {
                Some(Matches::Ids(input.read("matched")?))
            } else {
                input.optional("matched")?.map(Matches::Full)
            };
            let checks = Checks {
                matched,
                updates: input.optional("updates")?,
                events: input.optional("events")?,
                commands: input.optional("commands")?,
            };
            Self::Outputs(checks)
        };
        input.finish()?;
        Ok(expect)
    }

    pub fn stage(&self) -> Stage {
        match self {
            Self::Outputs(_) => Stage::Run,
            Self::Error(error) => error.stage,
        }
    }
}
