//! Synchronous, payload-free notifications for one run or a batch.

use crate::{Error, Route};

/// A component invocation. Steps start at one within each run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call<'a> {
    /// Zero-based input index in a batch. None for an individual run.
    pub item: Option<usize>,
    pub node: &'a str,
    pub step: usize,
}

/// Hooks run inline. Keep them brief and avoid blocking or panicking.
/// Dropping a pending run can leave a start without a finish.
pub trait Observer: Send + Sync {
    /// Immediately before calling the component, after admission checks.
    fn on_start(&self, _call: Call<'_>) {}

    /// Actual component return order, before staging or dispatch checks.
    fn on_finish(&self, _call: Call<'_>, _result: Result<(), &Error>) {}

    /// Once per successfully dispatched emission in logical step order.
    /// Zero targets means the emission became an unhandled completion.
    fn on_route(&self, _call: Call<'_>, _route: &Route, _targets: usize) {}

    /// Once for the final error of a run or rejected batch configuration.
    fn on_error(&self, _item: Option<usize>, _error: &Error) {}
}
