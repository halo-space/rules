use std::sync::Arc;

use rules::{Compiler, Observer};
use serde_json::Value;

use super::config::Config;
use super::error;
use super::run::{self, Observe, Run};
use crate::flow::Context;
use crate::{Component, Error};

/// Compiles each node with local rule functions and limits. Plans are
/// retained by the node, never shared through a global function registry.
#[derive(Default)]
pub struct Factory {
    compiler: Compiler,
    observe: Option<Arc<Observe>>,
}

impl Factory {
    /// Uses the supplied compiler for every node built by this factory.
    #[must_use]
    pub fn new(compiler: Compiler) -> Self {
        Self {
            compiler,
            observe: None,
        }
    }

    /// Creates a fresh rule observer for each invocation using its Flow context.
    #[must_use]
    pub fn with_observer<O: Observer>(
        mut self,
        make: impl Fn(&Context<'_>) -> O + Send + Sync + 'static,
    ) -> Self {
        self.observe = Some(run::observe(make));
        self
    }
}

impl crate::Factory for Factory {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let Config { rules, output } = Config::parse(config)?;
        let engine = self.compiler.compile_value(rules).map_err(error::build)?;
        Ok(Arc::new(Run::new(engine, output, self.observe.clone())?))
    }
}
