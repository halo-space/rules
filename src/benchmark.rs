//! Internal Criterion support. This module is not a stable public API.

use crate::compiler;
use crate::error::{Error, ErrorCode};
use crate::limits::Limits;
use crate::model::Fact;
use crate::runtime::network::{Network, State, Unsupported};

/// Precompiled topology used by internal Criterion scenarios.
#[doc(hidden)]
pub struct Topology {
    network: Network,
    limits: Limits,
}

impl Topology {
    /// Compiles a benchmark topology without constructing runtime state.
    pub fn from_json(source: &str, limits: Limits) -> Result<Self, Error> {
        let plan = compiler::from_json(source, &limits)?;
        let network = Network::compile(&plan).map_err(unsupported)?;
        Ok(Self { network, limits })
    }

    /// Loads Facts into fresh internal Network state.
    pub fn load(&self, facts: Vec<Fact>) -> Result<Runtime<'_>, Error> {
        let state = State::load(&self.network, self.limits, facts)?;
        Ok(Runtime { state })
    }
}

/// Settled internal runtime used only by Criterion scenarios.
#[doc(hidden)]
pub struct Runtime<'a> {
    state: State<'a>,
}

impl Runtime<'_> {
    /// Applies one internal update.
    pub fn update(&mut self, fact: Fact) -> Result<(), Error> {
        self.state.update(fact)
    }

    /// Applies one internal retract.
    pub fn retract(&mut self, fact_type: &str, id: &str) -> Result<(), Error> {
        self.state.retract(fact_type, id)
    }

    /// Settles and returns the current logical match count.
    pub fn matched(&self) -> Result<usize, Error> {
        self.state.snapshot().map(|snapshot| snapshot.matched.len())
    }
}

fn unsupported(error: Unsupported) -> Error {
    match error {
        Unsupported::PatternCount { rule_id, count } => Error::new(
            ErrorCode::InvalidSchema,
            format!(
                "benchmark Network requires non-empty rule `{rule_id}`, found {count} Patterns"
            ),
        ),
    }
}
