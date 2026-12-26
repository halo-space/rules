//! Phase-specific limits for rule definitions and decisions.

mod compile;
pub(super) mod config;
mod run;

use crate::Error;
use crate::error::{Code, Phase};

pub use compile::Compile;
pub use run::Run;

const MAX_CALLS: usize = 100_000;
const MAX_CALL_BYTES: usize = 4 * 1024 * 1024;
const MAX_ARGS_BYTES: usize = 8 * 1024 * 1024;

pub(crate) fn resource_limit_error(resource: &str, maximum: usize, attempted: usize) -> Error {
    Error::new(
        Code::ResourceLimitExceeded,
        format!("{resource} limit exceeded: maximum {maximum}, attempted {attempted}"),
    )
    .at(Phase::Limit, resource)
}
