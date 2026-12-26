//! Phase-specific limits for flow graphs and runs.

mod compile;
pub(super) mod config;
mod run;

use crate::Error;
use crate::error::limit;

pub use compile::Compile;
pub use run::Run;

pub(crate) fn check(name: &str, max: usize, actual: usize) -> Result<(), Error> {
    if actual > max {
        return Err(limit(name, max, actual));
    }
    Ok(())
}

pub(crate) fn checked_add(
    name: &str,
    current: usize,
    added: usize,
    max: usize,
) -> Result<usize, Error> {
    let actual = current
        .checked_add(added)
        .ok_or_else(|| limit(name, max, usize::MAX))?;
    check(name, max, actual)?;
    Ok(actual)
}
