//! Diagnostic codes, locations and serializable details for [`crate::Error`].

use serde::{Deserialize, Serialize};

use crate::json::record;

mod code;
pub(super) mod failure;
mod info;
mod path;

pub use code::Code;
pub use info::Info;
pub(crate) use path::Path;

record! {
    /// Stable phase and path information attached to a compiler or runtime error.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Location {
        phase: Phase,
        path: String,
    }
}

/// Execution phase that produced an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Rule parsing and compilation.
    Compile,
    /// Fact matching and expression evaluation.
    Match,
    /// Selected action execution.
    Action,
    /// Fact input validation.
    Fact,
    /// Resource budget enforcement.
    Limit,
}

impl Location {
    /// Returns the phase that produced the error.
    #[must_use]
    pub const fn phase(&self) -> Phase {
        self.phase
    }

    /// Returns the stable rule, pattern, or action path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}
