use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde_json::Value;

use crate::{Error, ExecutionContext, Message, Outcome, Route};

pub type BoxFuture<'a> = Pin<Box<dyn Future<Output = Result<Outcome, Error>> + Send + 'a>>;

pub trait Component: Send + Sync {
    fn routes(&self) -> &[Route];

    fn execute<'a>(&'a self, context: &'a ExecutionContext<'a>, message: Message) -> BoxFuture<'a>;
}

pub trait Factory: Send + Sync {
    /// Validates configuration and creates one reusable component.
    ///
    /// # Errors
    ///
    /// Returns an error when configuration is invalid or required resources
    /// cannot be initialized.
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error>;
}
