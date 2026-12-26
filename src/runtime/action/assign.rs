use serde_json::Value;

use crate::Error;
use crate::error::Code;
use crate::model::compiled::{Step, Target};
use crate::runtime::memory::Memory;
use crate::{Fact, Update};

use super::Hit;

pub(super) fn execute(
    target: &Target,
    value: Value,
    hit: &Hit<'_>,
    memory: &mut Memory,
) -> Result<Update, Error> {
    let binding = &target.binding;
    let handle = hit.bindings.get(binding).ok_or_else(|| {
        Error::new(
            Code::ActionTargetNotFound,
            format!("target binding `{binding}` was not found"),
        )
    })?;

    let (fact_type, fact_id) = {
        let fact = memory
            .fact_mut(handle)
            .ok_or_else(|| Error::new(Code::ActionTargetNotFound, "target fact was not found"))?;

        write(fact, &target.steps, value.clone())?;
        (fact.fact_type.clone(), fact.id.clone())
    };

    Ok(Update {
        fact_type,
        id: fact_id,
        path: target.path.clone(),
        value,
    })
}

fn write(fact: &mut Fact, path: &[Step], value: Value) -> Result<(), Error> {
    let mut current = &mut fact.data;

    if !current.is_object() {
        return Err(Error::new(
            Code::InvalidFact,
            "assign target fact data must be an object",
        ));
    }

    let (last, parents) = path
        .split_last()
        .ok_or_else(|| Error::new(Code::ActionTargetNotFound, "empty assign target"))?;
    for segment in parents {
        current = match segment {
            Step::Field(field) => current
                .as_object_mut()
                .and_then(|object| object.get_mut(field)),
            Step::Index(index) => current
                .as_array_mut()
                .and_then(|array| array.get_mut(*index)),
        }
        .ok_or_else(|| {
            Error::new(
                Code::ActionTargetNotFound,
                "target path segment does not exist",
            )
        })?;
    }

    match last {
        Step::Field(field) => {
            let object = current
                .as_object_mut()
                .ok_or_else(|| Error::new(Code::ActionTargetNotFound, "target is not an object"))?;
            object.insert(field.clone(), value);
        }
        Step::Index(index) => {
            let slot = current
                .as_array_mut()
                .and_then(|array| array.get_mut(*index))
                .ok_or_else(|| {
                    Error::new(
                        Code::ActionTargetNotFound,
                        "target array index does not exist",
                    )
                })?;
            *slot = value;
        }
    }

    Ok(())
}
