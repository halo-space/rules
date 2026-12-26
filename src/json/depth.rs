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
    if exceeds(value, maximum.saturating_sub(depth)) {
        return Err(resource_limit_error(
            resource,
            maximum,
            maximum.max(depth).saturating_add(1),
        ));
    }
    Ok(())
}

fn exceeds(value: &Value, remaining: usize) -> bool {
    let nested = |child: &Value| {
        matches!(child, Value::Array(_) | Value::Object(_)) && exceeds(child, remaining - 1)
    };
    match value {
        Value::Array(items) => remaining == 0 || items.iter().any(nested),
        Value::Object(fields) => remaining == 0 || fields.values().any(nested),
        _ => false,
    }
}

/// Leave shallow data to ordinary drop. Avoid constructing errors or
/// allocating an iterator stack on the common path.
pub(crate) fn release(value: &mut Value) {
    if exceeds(value, MAX) {
        discard([value.take()]);
    }
}

/// Drop deep trees iteratively. Keep one iterator per level, not a copy
/// of every sibling.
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
