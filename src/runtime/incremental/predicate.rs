use crate::error::{Code, Error};
use crate::expression::{Budget, Scope};
use crate::model::{Mode, compiled};

use super::super::condition;
use super::super::memory::FactHandle;
use super::layout::Path;
use super::store::State;

impl State<'_> {
    pub(super) fn condition(
        &self,
        path: &Path,
        pattern_index: usize,
        prefix: &[FactHandle],
        candidate: FactHandle,
    ) -> Result<bool, Error> {
        let stage = &path.patterns[pattern_index];
        let Some(condition) = stage.condition.as_ref() else {
            return Ok(true);
        };
        let current_fact = self
            .memory
            .fact(candidate)
            .ok_or_else(|| missing_handle_error("current pattern FactHandle does not resolve"))?;

        let budget = Budget::run(&self.limits);
        let mut alpha_scope = Scope::with(&self.index.payloads, &budget);
        alpha_scope.insert_fact(&stage.binding, current_fact);
        let mut join_scope = None;

        for predicate in &condition.predicates {
            let matched = match predicate {
                compiled::Predicate::Alpha(expr) => condition::evaluate(expr, &alpha_scope)?,
                compiled::Predicate::Join(expr) => {
                    let scope = join_scope.get_or_insert_with(|| {
                        self.scope(path, pattern_index, prefix, candidate, &budget)
                    });
                    let scope = match scope {
                        Ok(scope) => scope,
                        Err(error) => return Err(error.clone()),
                    };
                    condition::evaluate(expr, scope)?
                }
            };
            if !matched {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn scope<'a>(
        &'a self,
        path: &'a Path,
        pattern_index: usize,
        prefix: &[FactHandle],
        candidate: FactHandle,
        budget: &'a Budget,
    ) -> Result<Scope<'a>, Error> {
        let mut scope = Scope::with(&self.index.payloads, budget);
        let mut handles = prefix.iter();
        for stage in &path.patterns[..pattern_index] {
            if stage.mode == Mode::One {
                let handle = handles.next().ok_or_else(|| {
                    missing_handle_error("bound prefix is missing a mode-one FactHandle")
                })?;
                let fact = self
                    .memory
                    .fact(*handle)
                    .ok_or_else(|| missing_handle_error("bound FactHandle does not resolve"))?;
                scope.insert_fact(&stage.binding, fact);
            }
        }
        if handles.next().is_some() {
            return Err(missing_handle_error(
                "bound prefix has an unexpected FactHandle",
            ));
        }
        let current = &path.patterns[pattern_index];
        let fact = self
            .memory
            .fact(candidate)
            .ok_or_else(|| missing_handle_error("current pattern FactHandle does not resolve"))?;
        scope.insert_fact(&current.binding, fact);
        scope.bind_vars(&path.terminal.vars);
        Ok(scope)
    }
}

pub(super) fn missing_handle_error(message: &str) -> Error {
    Error::new(Code::InvalidFact, message)
}
