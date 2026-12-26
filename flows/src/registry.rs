use std::collections::HashMap;
use std::collections::hash_map::Entry;

use crate::{Error, Factory, error::Code};

mod handler;

#[derive(Default)]
pub struct Registry {
    factories: HashMap<String, Box<dyn Factory>>,
}

impl Registry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a [`Factory`] or a constructor `fn(&Value) -> Result<C, Error>`
    /// for a concrete component `C`. Use [`Self::bind`] for a shared async handler.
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
                Code::InvalidDefinition,
                "component kind must be non-empty and trimmed",
            ));
        }
        match self.factories.entry(kind) {
            Entry::Vacant(slot) => {
                slot.insert(Box::new(factory));
                Ok(())
            }
            Entry::Occupied(slot) => Err(Error::new(
                Code::DuplicateComponent,
                format!("component kind '{}' is already registered", slot.key()),
            )),
        }
    }

    pub(crate) fn get(&self, kind: &str) -> Option<&dyn Factory> {
        self.factories.get(kind).map(Box::as_ref)
    }
}
