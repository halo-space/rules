pub(crate) mod compiled;
mod fact;
mod output;
mod plan;
pub(crate) mod raw;
pub(crate) mod typed;

pub use fact::Fact;
pub use output::{Event, FactRef, Invocation, Matched, Output, UpdatedFact};

pub(crate) use compiled::Compiled;
pub(crate) use plan::Plan;
pub(crate) use raw::Raw;
pub(crate) use typed::Typed;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cardinality {
    One,
    Exists,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HitPolicy {
    All,
    First,
    Priority,
    Unique,
}
