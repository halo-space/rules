use crate::run::Options;
use crate::{Error, Vars};

/// Generic metadata and cooperative controls for one component invocation.
#[derive(Debug)]
pub struct Node<'a> {
    vars: &'a Vars,
    options: &'a Options,
    id: &'a str,
    step: usize,
}

impl<'a> Node<'a> {
    pub(crate) fn new(vars: &'a Vars, options: &'a Options, id: &'a str, step: usize) -> Self {
        Self {
            vars,
            options,
            id,
            step,
        }
    }

    /// Returns the immutable business variables supplied for the run.
    #[must_use]
    pub const fn vars(&self) -> &Vars {
        self.vars
    }

    /// Returns the current node id.
    #[must_use]
    pub const fn id(&self) -> &str {
        self.id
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
        self.options.check(self.id, self.step)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::Node;
    use crate::run::{Cancellation, Options};
    use crate::{Vars, error::Code};

    #[test]
    fn deadline_does_not_signal_cancellation() {
        use std::future::Future;
        use std::task::{Context as Task, Waker};

        let vars = Vars::new();
        let expired = Options::new().with_deadline(std::time::Instant::now());
        for options in [
            expired.clone(),
            expired.with_cancellation(Cancellation::new()),
        ] {
            let ctx = Node::new(&vars, &options, "parse", 1);
            let mut task = Task::from_waker(Waker::noop());
            assert!(std::pin::pin!(ctx.cancelled()).poll(&mut task).is_pending());
            assert_eq!(ctx.check().unwrap_err().code(), Code::DeadlineExceeded);
        }
    }

    #[test]
    fn exposes_business_values_and_control_metadata() {
        let vars = Vars::from(BTreeMap::from([("tenant".to_owned(), json!("one"))]));
        let cancellation = Cancellation::new();
        let options = Options::new().with_cancellation(cancellation.clone());
        let execution = Node::new(&vars, &options, "parse", 3);

        assert_eq!(execution.vars().get("tenant"), Some(&json!("one")));
        assert_eq!(execution.id(), "parse");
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
