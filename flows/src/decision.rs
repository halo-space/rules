use std::sync::Arc;

use rules::{Engine, Fact};
use serde::Deserialize;
use serde_json::Value;

use crate::flow::Context;
use crate::{
    BoxFuture, Component, Emit, Error, ErrorCode, Factory as ComponentFactory, Message, Outcome,
    Registry, Route,
};

pub const KIND: &str = "decision";
pub const MATCHED: &str = "matched";
pub const UNMATCHED: &str = "unmatched";

#[derive(Debug, Default)]
pub struct Factory;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    rules: Value,
}

struct Evaluator {
    engine: Engine,
    routes: Vec<Route>,
}

impl ComponentFactory for Factory {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let config: Config = serde_json::from_value(config.clone()).map_err(|error| {
            Error::new(
                ErrorCode::InvalidConfiguration,
                format!("invalid decision configuration: {error}"),
            )
        })?;
        let input = serde_json::to_string(&config.rules).map_err(|error| {
            Error::new(
                ErrorCode::InvalidConfiguration,
                format!("cannot serialize decision rules: {error}"),
            )
        })?;
        let engine = Engine::from_json(input).map_err(|error| {
            Error::new(
                ErrorCode::InvalidConfiguration,
                format!("cannot compile decision rules: {error}"),
            )
            .with_cause(error)
        })?;
        Ok(Arc::new(Evaluator {
            engine,
            routes: vec![Route::new(MATCHED)?, Route::new(UNMATCHED)?],
        }))
    }
}

impl Component for Evaluator {
    fn routes(&self) -> &[Route] {
        &self.routes
    }

    fn execute<'a>(&'a self, _context: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            let (payload, metadata) = message.into_parts();
            let facts: Vec<Fact> = serde_json::from_value(payload).map_err(|error| {
                Error::new(
                    ErrorCode::InvalidMessage,
                    format!("decision payload must be a Fact array: {error}"),
                )
            })?;
            let decision = self.engine.execute(facts).map_err(|error| {
                Error::new(
                    ErrorCode::ComponentExecution,
                    format!("decision execution failed: {error}"),
                )
                .with_cause(error)
            })?;
            let selected = if decision.matched.is_empty() {
                UNMATCHED
            } else {
                MATCHED
            };
            let payload = serde_json::to_value(decision).map_err(|error| {
                Error::new(
                    ErrorCode::ComponentExecution,
                    format!("cannot serialize decision: {error}"),
                )
            })?;
            Ok(Outcome::Emit(vec![Emit::new(
                Route::new(selected)?,
                Message::with_metadata(payload, metadata),
            )]))
        })
    }
}

/// Registers the built-in decision component.
///
/// # Errors
///
/// Returns an error when `decision` is already registered.
pub fn register(registry: &mut Registry) -> Result<(), Error> {
    registry.register(KIND, Factory)
}
