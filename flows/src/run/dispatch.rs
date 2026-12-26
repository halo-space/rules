use crate::plan::Node;
use crate::{Completion, Error, Outcome, Route, error::Code};

use super::buffer::Buffer;

/// Returns the number of emissions, independent of fan-out.
pub(super) fn apply(
    source: usize,
    step: usize,
    node: &Node,
    outcome: Outcome,
    buffer: &mut Buffer<'_>,
    mut routed: impl FnMut(&Route, usize),
) -> Result<usize, Error> {
    let emissions = match outcome {
        Outcome::Complete(message) => {
            buffer.complete(Completion::Complete {
                node: node.id.to_string(),
                message,
            })?;
            return Ok(0);
        }
        Outcome::Emit(emissions) if emissions.is_empty() => {
            return Err(Error::new(
                Code::ComponentExecution,
                "component emitted no routes",
            ));
        }
        Outcome::Emit(emissions) => emissions,
    };
    let count = emissions.len();
    for emission in emissions {
        let (route, message) = emission.into_parts();
        let (declared, targets) = node.routes.get_key_value(&route).ok_or_else(|| {
            Error::new(
                Code::UnsupportedRoute,
                format!("component emitted undeclared route '{route}'"),
            )
        })?;
        match targets.as_slice().split_last() {
            Some((&last, others)) => buffer.enqueue(source, step, others, last, message)?,
            None => buffer.complete(Completion::Unhandled {
                node: node.id.to_string(),
                route,
                message,
            })?,
        }
        routed(declared, targets.as_slice().len());
    }
    Ok(count)
}
