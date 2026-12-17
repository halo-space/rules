use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::model::{
    Fact, UpdatedFact,
    compiled::{Step, Target},
};

use super::{Context, Hit};

pub(super) fn execute(
    target: &Target,
    value: Value,
    hit: &Hit,
    ctx: &mut Context,
) -> Result<(), Error> {
    let binding = &target.binding;
    let handle = hit.bindings.get(binding).copied().ok_or_else(|| {
        Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("target binding `{binding}` was not found"),
        )
    })?;

    let (fact_type, fact_id) = {
        let fact = ctx.fact_mut(handle).ok_or_else(|| {
            Error::new(ErrorCode::ActionTargetNotFound, "target fact was not found")
        })?;

        write(fact, &target.steps, value.clone())?;
        (fact.fact_type.clone(), fact.id.clone())
    };

    ctx.push_update(UpdatedFact {
        fact_type,
        id: fact_id,
        path: target.path.clone(),
        value,
    })?;

    Ok(())
}

fn write(fact: &mut Fact, path: &[Step], value: Value) -> Result<(), Error> {
    let mut current = &mut fact.data;

    if !current.is_object() {
        return Err(Error::new(
            ErrorCode::InvalidFact,
            "assign target fact data must be an object",
        ));
    }

    let (last, parents) = path
        .split_last()
        .ok_or_else(|| Error::new(ErrorCode::ActionTargetNotFound, "empty assign target"))?;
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
                ErrorCode::ActionTargetNotFound,
                "target path segment does not exist",
            )
        })?;
    }

    match last {
        Step::Field(field) => {
            let object = current.as_object_mut().ok_or_else(|| {
                Error::new(ErrorCode::ActionTargetNotFound, "target is not an object")
            })?;
            object.insert(field.clone(), value);
        }
        Step::Index(index) => {
            let slot = current
                .as_array_mut()
                .and_then(|array| array.get_mut(*index))
                .ok_or_else(|| {
                    Error::new(
                        ErrorCode::ActionTargetNotFound,
                        "target array index does not exist",
                    )
                })?;
            *slot = value;
        }
    }

    Ok(())
}
