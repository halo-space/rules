use std::sync::Arc;

use serde_json::Value;

use super::handler;
use crate::{Component, Error, Factory, Route};

pub(crate) enum Registration {
    Factory(Box<dyn Factory>),
    Bound(Arc<dyn Component>),
}

impl Registration {
    pub(crate) fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        match self {
            Self::Factory(factory) => factory.build(config),
            Self::Bound(handler) => {
                handler::check(config)?;
                Ok(Arc::clone(handler))
            }
        }
    }

    // Only bind stores a library-owned handler with fixed routes.
    pub(crate) fn routes(&self, config: &Value) -> Result<Option<&[Route]>, Error> {
        match self {
            Self::Factory(_) => Ok(None),
            Self::Bound(handler) => {
                handler::check(config)?;
                Ok(Some(handler.routes()))
            }
        }
    }
}
