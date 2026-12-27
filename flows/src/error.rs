//! Diagnostic codes, join details and serializable snapshots of [`crate::Error`].

use crate::Error;

mod code;
pub(super) mod failure;
mod info;
mod join;
pub(super) mod path;

pub use code::Code;
pub use info::Info;
pub use join::Join;

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::new(Code::InvalidDefinition, message)
}

pub(crate) fn limit(name: &str, max: usize, actual: usize) -> Error {
    Error::new(
        Code::ResourceLimitExceeded,
        format!("resource limit '{name}' exceeded: maximum {max}, actual {actual}"),
    )
}
