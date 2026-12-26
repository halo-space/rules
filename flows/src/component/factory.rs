use std::sync::Arc;

use serde_json::Value;

use crate::{Component, Error};

/// Creates one configured component per graph node during compilation.
/// A function or closure taking `&Value` and returning `Result<C, Error>`
/// implements this trait for any concrete [`Component`] type `C`.
pub trait Factory: Send + Sync {
    /// Validates configuration and creates one reusable component.
    ///
    /// # Errors
    ///
    /// Returns an error when configuration is invalid or required resources
    /// cannot be initialized.
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error>;
}

impl<F, C> Factory for F
where
    F: Fn(&Value) -> Result<C, Error> + Send + Sync,
    C: Component + 'static,
{
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        Ok(Arc::new(self(config)?))
    }
}
