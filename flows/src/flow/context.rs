use serde_json::Value;

use crate::run::Options;
use crate::{Context as BusinessContext, Error};

/// Generic metadata and cooperative controls for one component invocation.
#[derive(Debug)]
pub struct Context<'a> {
    business: &'a BusinessContext,
    options: &'a Options,
    node_id: &'a str,
    step: usize,
}

impl<'a> Context<'a> {
    pub(crate) fn new(
        business: &'a BusinessContext,
        options: &'a Options,
        node_id: &'a str,
        step: usize,
    ) -> Self {
        Self {
            business,
            options,
            node_id,
            step,
        }
    }

    /// Returns the immutable business context supplied for the run.
    #[must_use]
    pub const fn context(&self) -> &BusinessContext {
        self.business
    }

    /// Looks up one business context variable.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.business.get(name)
    }

    /// Returns all business context variables.
    #[must_use]
    pub const fn variables(&self) -> &std::collections::BTreeMap<String, Value> {
        self.business.variables()
    }

    /// Returns the current node id.
    #[must_use]
    pub const fn node_id(&self) -> &str {
        self.node_id
    }

    /// Returns the one-based step number for this invocation.
    #[must_use]
    pub const fn step(&self) -> usize {
        self.step
    }

    /// Waits for explicit cancellation. Without a token this stays pending.
    /// Race this future against host work. Deadlines remain separate.
    pub async fn cancelled(&self) {
        self.options.cancelled().await;
    }

    /// Checks cancellation and deadline state during component work.
    ///
    /// # Errors
    ///
    /// Returns `Cancelled` or `DeadlineExceeded` with the current node and
    /// step when the run control has fired.
    pub fn check(&self) -> Result<(), Error> {
        self.options.check(self.node_id, self.step)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::Context;
    use crate::run::{Cancellation, Options};
    use crate::{Context as BusinessContext, error::Code};

    #[test]
    fn deadline_does_not_signal_cancellation() {
        use std::future::Future;
        use std::task::{Context as Task, Waker};

        let business = BusinessContext::new();
        let expired = Options::new().with_deadline(std::time::Instant::now());
        for options in [
            expired.clone(),
            expired.with_cancellation(Cancellation::new()),
        ] {
            let ctx = Context::new(&business, &options, "parse", 1);
            let mut task = Task::from_waker(Waker::noop());
            assert!(
                Box::pin(ctx.cancelled())
                    .as_mut()
                    .poll(&mut task)
                    .is_pending()
            );
            assert_eq!(ctx.check().unwrap_err().code(), Code::DeadlineExceeded);
        }
    }

    #[test]
    fn exposes_business_values_and_control_metadata() {
        let business =
            BusinessContext::from_variables(BTreeMap::from([("tenant".to_owned(), json!("one"))]));
        let cancellation = Cancellation::new();
        let options = Options::new().with_cancellation(cancellation.clone());
        let execution = Context::new(&business, &options, "parse", 3);

        assert_eq!(execution.get("tenant"), Some(&json!("one")));
        assert_eq!(execution.node_id(), "parse");
        assert_eq!(execution.step(), 3);

        cancellation.cancel();
        let error = execution
            .check()
            .expect_err("cancellation should be observable");
        assert_eq!(error.code(), Code::Cancelled);
        assert_eq!(error.node(), Some("parse"));
        assert_eq!(error.step(), Some(3));
    }
}
