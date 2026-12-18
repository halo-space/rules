use std::sync::Arc;

use rules::{Decision, Engine, Fact};
use serde_json::Value;

use super::error;
use super::output::Output;
use super::{MATCHED, UNMATCHED};
use crate::flow::Context;
use crate::{BoxFuture, Component, Emit, Error, Message, Outcome, Route, error::Code};

pub(super) type Observe =
    dyn Fn(&Context<'_>, &Engine, Vec<Fact>) -> Result<Decision, rules::Error> + Send + Sync;

pub(super) fn observe<O: rules::Observer>(
    make: impl Fn(&Context<'_>) -> O + Send + Sync + 'static,
) -> Arc<Observe> {
    Arc::new(move |ctx, engine, facts| engine.execute_with_observer(facts, &mut make(ctx)))
}

pub(super) struct Run {
    engine: Engine,
    output: Output,
    observe: Option<Arc<Observe>>,
    routes: [Route; 2],
}

impl Run {
    pub(super) fn new(
        engine: Engine,
        output: Output,
        observe: Option<Arc<Observe>>,
    ) -> Result<Self, Error> {
        Ok(Self {
            engine,
            output,
            observe,
            routes: [Route::new(MATCHED)?, Route::new(UNMATCHED)?],
        })
    }

    fn evaluate(&self, ctx: &Context<'_>, payload: Value) -> Result<Decision, Error> {
        let facts: Vec<Fact> = serde_json::from_value(payload).map_err(|error| {
            Error::new(
                Code::InvalidMessage,
                format!("decision payload must be a Fact array: {error}"),
            )
        })?;
        match &self.observe {
            Some(observe) => observe(ctx, &self.engine, facts),
            None => self.engine.execute(facts),
        }
        .map_err(error::run)
    }
}

impl Component for Run {
    fn routes(&self) -> &[Route] {
        &self.routes
    }

    fn execute<'a>(&'a self, ctx: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            let (payload, metadata) = message.into_parts();
            let decision = self.evaluate(ctx, payload)?;
            let [matched, unmatched] = &self.routes;
            let route = if decision.matched.is_empty() {
                unmatched
            } else {
                matched
            };
            let payload = self.output.encode(decision)?;
            Ok(Outcome::Emit(vec![Emit::new(
                route.clone(),
                Message::with_metadata(payload, metadata),
            )]))
        })
    }
}
