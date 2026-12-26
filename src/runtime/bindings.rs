use std::collections::HashMap;

use serde_json::Value;

use crate::error::Code;
use crate::expression::Scope;
use crate::model::compiled;
use crate::{Error, Fact};

use super::hit::Bindings;
use super::memory::{FactHandle, Memory};

mod refs;
pub(super) use refs::Refs;

fn resolve<'a>(memory: &'a Memory, binding: &str, handle: FactHandle) -> Result<&'a Fact, Error> {
    memory.fact(handle).ok_or_else(|| {
        Error::new(
            Code::InvalidFact,
            format!("Hit binding `{binding}` references an unknown FactHandle"),
        )
    })
}

pub(super) fn scope<'a>(
    bindings: &Bindings<'a>,
    memory: &'a Memory,
    payloads: &'a HashMap<String, Value>,
    vars: Option<&'a compiled::Vars>,
    budget: &'a crate::expression::Budget,
) -> Result<Scope<'a>, Error> {
    let mut scope = Scope::with(payloads, budget);
    bindings.visit(|binding, handle| {
        scope.insert_fact(binding, resolve(memory, binding, handle)?);
        Ok(())
    })?;
    scope.bind_vars(vars);
    Ok(scope)
}
