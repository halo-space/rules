use std::sync::Arc;

use serde_json::Value;

use super::Registry;
use crate::flow::Context;
use crate::{BoxFuture, Component, Error, ErrorCode, Factory, Message, Route};

impl Registry {
    /// Binds an async handler shared by all nodes of this kind.
    ///
    /// Pass `[]` for a terminal handler. Nodes may omit `config` or supply
    /// `null` or `{}`. Use [`Self::register`] for per-node initialization.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid kind, a duplicate kind or an invalid
    /// route label. Plan compilation checks route uniqueness and wiring.
    pub fn bind<'a, F>(
        &mut self,
        kind: impl Into<String>,
        routes: impl IntoIterator<Item = &'a str>,
        call: F,
    ) -> Result<(), Error>
    where
        F: for<'ctx> Fn(&'ctx Context<'ctx>, Message) -> BoxFuture<'ctx> + Send + Sync + 'static,
    {
        let routes = routes
            .into_iter()
            .map(Route::new)
            .collect::<Result<_, _>>()?;
        self.register(kind, Bound(Arc::new(Handler { routes, call })))
    }
}

struct Bound(Arc<dyn Component>);

impl Factory for Bound {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        if config.is_null() || config.as_object().is_some_and(serde_json::Map::is_empty) {
            return Ok(Arc::clone(&self.0));
        }
        Err(Error::new(
            ErrorCode::InvalidConfiguration,
            "function nodes do not accept configuration",
        ))
    }
}

struct Handler<F> {
    routes: Vec<Route>,
    call: F,
}

impl<F> Component for Handler<F>
where
    F: for<'a> Fn(&'a Context<'a>, Message) -> BoxFuture<'a> + Send + Sync,
{
    fn routes(&self) -> &[Route] {
        &self.routes
    }

    fn execute<'a>(&'a self, context: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
        (self.call)(context, message)
    }
}
