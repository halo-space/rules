use super::Call;
use crate::{Error, Route};

/// Hooks run inline. Keep them brief and avoid blocking or panicking.
/// Dropping a pending run can leave a start without a finish.
pub trait Observer: Send + Sync {
    /// Immediately before calling the component, after admission checks.
    fn on_start(&self, _call: Call<'_>) {}

    /// Actual invocation finish order, before staging or dispatch checks.
    /// A suspended call stopped by the runner reports its control error.
    fn on_finish(&self, _call: Call<'_>, _result: Result<(), &Error>) {}

    /// Once per successfully dispatched emission in logical step order.
    /// Zero targets means the emission became an unhandled completion.
    fn on_route(&self, _call: Call<'_>, _route: &Route, _targets: usize) {}

    /// Once for the final error of a run or rejected batch configuration.
    fn on_error(&self, _item: Option<usize>, _error: &Error) {}
}
