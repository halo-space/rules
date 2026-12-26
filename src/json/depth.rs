use serde_json::Value;

use crate::Error;
use crate::limits::resource_limit_error;

/// Match the JSON decoder, which rejects the 128th container.
pub(crate) const MAX: usize = 127;

/// Enclosing containers count towards the same ceiling as the value.
pub(crate) fn check(
    value: &Value,
    depth: usize,
    maximum: usize,
    resource: &str,
) -> Result<(), Error> {
    let maximum = maximum.min(MAX);
    if depth >= maximum && (value.is_object() || value.is_array()) {
        return Err(resource_limit_error(
            resource,
            maximum,
            depth.saturating_add(1),
        ));
    }
    match value {
        Value::Array(values) => values
            .iter()
            .try_for_each(|child| check(child, depth + 1, maximum, resource)),
        Value::Object(values) => values
            .values()
            .try_for_each(|child| check(child, depth + 1, maximum, resource)),
        _ => Ok(()),
    }
}

/// Drop untrusted trees iteratively. Keep one iterator per level, not a copy
/// of every sibling. Reuse that storage across all facts in a rejected input.
pub(crate) fn discard(values: impl IntoIterator<Item = Value>) {
    let mut stack = Vec::new();
    for value in values {
        push(value, &mut stack);
        while let Some(children) = stack.last_mut() {
            let item = match children {
                Children::Array(items) => items.next(),
                Children::Object(fields) => fields.next().map(|(_, value)| value),
            };
            if let Some(child) = item {
                push(child, &mut stack);
            } else {
                stack.pop();
            }
        }
    }
}

enum Children {
    Array(std::vec::IntoIter<Value>),
    Object(serde_json::map::IntoIter),
}

fn push(value: Value, stack: &mut Vec<Children>) {
    match value {
        Value::Array(items) => stack.push(Children::Array(items.into_iter())),
        Value::Object(fields) => stack.push(Children::Object(fields.into_iter())),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}
