mod expect;
mod record;
mod stub;

use std::collections::HashSet;

use rules::{Compiler, Fact, json};

use crate::Result;
pub use expect::{Checks, Expect, Failure, Matches, Stage};
use record::Record;

pub struct Suite<T = Expect> {
    pub compiler: Compiler,
    pub cases: Vec<Case<T>>,
}

pub struct Case<T> {
    pub name: String,
    pub facts: Vec<Fact>,
    pub expect: T,
}

pub fn parse(text: &str, limit: usize) -> Result<Suite> {
    load(text, limit, assertion)
}

/// Comparison and coverage validate optional assertions without grading them.
pub fn replay(text: &str, limit: usize) -> Result<Suite<()>> {
    load(text, limit, |input, facts| {
        if input.has("expect") {
            assertion(input, facts)?;
        }
        Ok(())
    })
}

fn load<T>(
    text: &str,
    limit: usize,
    parse: impl Fn(&mut Record, &[Fact]) -> Result<T>,
) -> Result<Suite<T>> {
    let mut input = Record::new("$".into(), json::decode(text, limit)?)?;
    let mut compiler = Compiler::new();
    if input.has("stubs") {
        for stub in input.each("stubs", stub::Stub::parse)? {
            stub.register(&mut compiler)?;
        }
    }
    let cases = input.each("cases", |mut input| {
        let name: String = input.read("name")?;
        let facts: Vec<Fact> = input.read("facts")?;
        let expect = parse(&mut input, &facts)?;
        input.finish()?;
        Ok(Case {
            name,
            facts,
            expect,
        })
    })?;
    input.finish()?;
    if cases.is_empty() {
        return Err("$.cases: expected at least one case".into());
    }
    let mut names = HashSet::new();
    for (i, case) in cases.iter().enumerate() {
        if case.name.trim().is_empty() || !names.insert(&case.name) {
            return Err(format!("$.cases[{i}].name: expected a unique nonempty name").into());
        }
    }
    Ok(Suite { compiler, cases })
}

fn assertion(input: &mut Record, facts: &[Fact]) -> Result<Expect> {
    let expect = Expect::parse(input.child("expect")?)?;
    if expect.stage() == Stage::Compile && !facts.is_empty() {
        return Err(format!("{}.facts: compile cases require an empty array", input.path).into());
    }
    Ok(expect)
}
