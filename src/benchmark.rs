//! Internal Criterion support. This module is not a stable public API.

use crate::Fact;
use crate::compiler;
use crate::error::{Code, Error};
use crate::limits::Limits;
use crate::model::{Matched, Plan};
use crate::runtime::incremental::{CompileError, Index, State};
use crate::runtime::{self, incremental::Matches};

/// Compiled lifecycle fixture used by internal Criterion scenarios.
#[doc(hidden)]
pub struct Lifecycle {
    index: Index,
    plan: Plan,
    limits: Limits,
}

impl Lifecycle {
    /// Compiles a benchmark index without constructing runtime state.
    pub fn from_json(source: &str, limits: Limits) -> Result<Self, Error> {
        let plan = compiler::from_json(source, &limits)?;
        let index = Index::compile(&plan).map_err(compile_error)?;
        Ok(Self {
            index,
            plan,
            limits,
        })
    }

    /// Scans and selects the same match-only output as the incremental fixture.
    pub fn scan(&self, facts: Vec<Fact>) -> Result<Vec<Matched>, Error> {
        runtime::validate_input(&facts, &self.limits)?;
        let ctx = runtime::Context::new(facts, &self.limits, self.plan.payloads());
        let (hits, _) = runtime::r#match(self.plan.rules(), &ctx, &self.limits, None)?;
        let hits = runtime::apply_policy(hits, self.plan.policy())?;
        Ok(Matches::from_hits(&hits, |handle| ctx.memory.fact(handle))?.matched)
    }

    /// Loads Facts into fresh incremental state.
    pub fn load(&self, facts: Vec<Fact>) -> Result<Runtime<'_>, Error> {
        let state = State::load(&self.index, self.limits, facts)?;
        Ok(Runtime { state })
    }
}

/// Settled internal runtime used only by Criterion scenarios.
#[doc(hidden)]
pub struct Runtime<'a> {
    state: State<'a>,
}

impl Runtime<'_> {
    /// Applies one internal insert.
    pub fn insert(&mut self, fact: Fact) -> Result<(), Error> {
        self.state.insert(fact)
    }

    /// Applies one internal update.
    pub fn update(&mut self, fact: Fact) -> Result<(), Error> {
        self.state.update(fact)
    }

    /// Applies one internal retract.
    pub fn retract(&mut self, fact_type: &str, id: &str) -> Result<(), Error> {
        self.state.retract(fact_type, id)
    }

    /// Materializes selected bindings without executing actions.
    pub fn snapshot(&self) -> Result<Vec<Matched>, Error> {
        Ok(self.state.snapshot()?.matched)
    }

    /// Settles and returns the current logical match count.
    pub fn matched(&self) -> Result<usize, Error> {
        self.state.snapshot().map(|snapshot| snapshot.matched.len())
    }
}

fn compile_error(error: CompileError) -> Error {
    match error {
        CompileError::PatternCount { rule_id, count } => Error::new(
            Code::InvalidSchema,
            format!(
                "incremental benchmark requires non-empty rule `{rule_id}`, found {count} Patterns"
            ),
        ),
    }
}
