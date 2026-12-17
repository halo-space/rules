use std::collections::HashMap;
use std::sync::Arc;

use crate::{Error, ErrorCode, Factory};

mod handler;

#[derive(Default)]
pub struct Registry {
    factories: HashMap<String, Arc<dyn Factory>>,
}

impl Registry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers one component factory under a stable kind.
    ///
    /// # Errors
    ///
    /// Returns an error when the kind is empty, untrimmed, or already present.
    pub fn register(
        &mut self,
        kind: impl Into<String>,
        factory: impl Factory + 'static,
    ) -> Result<(), Error> {
        let kind = kind.into();
        if kind.is_empty() || kind.trim() != kind {
            return Err(Error::new(
                ErrorCode::InvalidDefinition,
                "component kind must be non-empty and trimmed",
            ));
        }
        if self.factories.contains_key(&kind) {
            return Err(Error::new(
                ErrorCode::DuplicateComponent,
                format!("component kind '{kind}' is already registered"),
            ));
        }
        self.factories.insert(kind, Arc::new(factory));
        Ok(())
    }

    pub(crate) fn get(&self, kind: &str) -> Option<&Arc<dyn Factory>> {
        self.factories.get(kind)
    }
}
