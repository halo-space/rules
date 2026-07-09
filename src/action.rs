use std::collections::HashMap;
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use serde_json::Value;

use crate::error::Error;

type Handler = dyn Fn(&Value) -> Result<Value, Error> + Send + Sync + 'static;

#[derive(Clone, Default)]
pub(crate) struct Actions {
    handlers: Arc<HashMap<String, Arc<Handler>>>,
}

impl Actions {
    pub(crate) fn insert<F>(&mut self, name: impl Into<String>, handler: F)
    where
        F: Fn(&Value) -> Result<Value, Error> + Send + Sync + 'static,
    {
        Arc::make_mut(&mut self.handlers).insert(name.into(), Arc::new(handler));
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Arc<Handler>> {
        self.handlers.get(name)
    }
}

impl Debug for Actions {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Actions")
            .field("len", &self.handlers.len())
            .finish()
    }
}
