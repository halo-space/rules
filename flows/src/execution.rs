use serde_json::Value;

use crate::{Context, Error, RunOptions};

/// Generic metadata and cooperative controls for one component invocation.
#[derive(Debug)]
pub struct ExecutionContext<'a> {
    business: &'a Context,
    options: &'a RunOptions,
    node_id: &'a str,
    step: usize,
}

impl<'a> ExecutionContext<'a> {
    pub(crate) fn new(
        business: &'a Context,
        options: &'a RunOptions,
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
    pub const fn context(&self) -> &Context {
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

    use super::ExecutionContext;
    use crate::{CancellationToken, Context, ErrorCode, RunOptions};

    #[test]
    fn exposes_business_values_and_control_metadata() {
        let business =
            Context::from_variables(BTreeMap::from([("tenant".to_owned(), json!("one"))]));
        let token = CancellationToken::new();
        let options = RunOptions::new().with_cancellation(token.clone());
        let execution = ExecutionContext::new(&business, &options, "parse", 3);

        assert_eq!(execution.get("tenant"), Some(&json!("one")));
        assert_eq!(execution.node_id(), "parse");
        assert_eq!(execution.step(), 3);

        token.cancel();
        let error = execution
            .check()
            .expect_err("cancellation should be observable");
        assert_eq!(error.code(), ErrorCode::Cancelled);
        assert_eq!(error.node(), Some("parse"));
        assert_eq!(error.step(), Some(3));
    }
}
