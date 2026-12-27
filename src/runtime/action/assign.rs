use serde_json::Value;

use crate::Error;
use crate::error::Code;
use crate::expression::Operand;
use crate::model::compiled::{Step, Target};
use crate::runtime::memory::{FactHandle, Memory};
use crate::runtime::output::Change;

use super::Hit;

/// The resolved address borrows only the plan, never the fact being changed.
pub(super) struct Place<'a> {
    handle: FactHandle,
    parents: &'a [Step],
    last: &'a Step,
}

pub(super) fn prepare<'plan: 'a, 'a>(
    target: &'plan Target,
    value: Operand<'a, 'a>,
    hit: &Hit<'_>,
    memory: &'a Memory,
) -> Result<(Place<'plan>, Change<'a>), Error> {
    let binding = &target.binding;
    let handle = hit
        .bindings
        .get(binding)
        .ok_or_else(|| missing(format!("target binding `{binding}` was not found")))?;
    let fact = memory
        .fact(handle)
        .ok_or_else(|| missing("target fact was not found"))?;
    if !fact.data.is_object() {
        return Err(Error::new(
            Code::InvalidFact,
            "assign target fact data must be an object",
        ));
    }
    let (last, parents) = target
        .steps
        .split_last()
        .ok_or_else(|| missing("empty assign target"))?;
    let place = Place {
        handle,
        parents,
        last,
    };
    place.check(&fact.data)?;
    value.embedded(target.steps.len(), "fact depth")?;
    let change = Change {
        fact_type: &fact.fact_type,
        id: &fact.id,
        path: &target.path,
        value,
    };
    Ok((place, change))
}

impl Place<'_> {
    fn check(&self, mut current: &Value) -> Result<(), Error> {
        for step in self.parents {
            current = match step {
                Step::Field(key) => current.get(key),
                Step::Index(index) => current.get(*index),
            }
            .ok_or_else(|| missing("target path segment does not exist"))?;
        }
        match self.last {
            Step::Field(_) if !current.is_object() => Err(missing("target is not an object")),
            Step::Index(i) if current.get(*i).is_none() => {
                Err(missing("target array index does not exist"))
            }
            Step::Field(_) | Step::Index(_) => Ok(()),
        }
    }

    /// No user code runs between checking the path and applying the admitted update.
    pub(super) fn write(self, memory: &mut Memory, value: &Value) -> Result<(), Error> {
        let fact = memory
            .fact_mut(self.handle)
            .ok_or_else(|| missing("target fact was not found"))?;
        let mut current = &mut fact.data;
        for step in self.parents {
            current = match step {
                Step::Field(key) => current.get_mut(key),
                Step::Index(index) => current.get_mut(*index),
            }
            .ok_or_else(|| missing("target path segment does not exist"))?;
        }
        match self.last {
            Step::Field(key) => {
                let object = current
                    .as_object_mut()
                    .ok_or_else(|| missing("target is not an object"))?;
                object.insert(key.clone(), value.clone());
            }
            Step::Index(i) => {
                let slot = current
                    .get_mut(*i)
                    .ok_or_else(|| missing("target array index does not exist"))?;
                *slot = value.clone();
            }
        }
        Ok(())
    }
}

fn missing(message: impl Into<String>) -> Error {
    Error::new(Code::ActionTargetNotFound, message)
}
