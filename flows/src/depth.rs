use serde_json::Value;

use crate::{Error, error::limit};

// Match the structural ceiling for rule data. Each value is its own root.
pub(super) const MAX: usize = 127;

pub(super) fn check(value: &Value, resource: &str) -> Result<(), Error> {
    if exceeds(value, MAX) {
        return Err(limit(resource, MAX, MAX + 1));
    }
    Ok(())
}

fn exceeds(value: &Value, remaining: usize) -> bool {
    match value {
        Value::Array(items) => {
            remaining == 0 || items.iter().any(|item| exceeds(item, remaining - 1))
        }
        Value::Object(fields) => {
            remaining == 0 || fields.values().any(|item| exceeds(item, remaining - 1))
        }
        _ => false,
    }
}

/// Leave bounded trees to ordinary drop. For deeper trees keep one iterator
/// per level so a wide container never needs a second copy of its children.
pub(super) fn discard(value: &mut Value) {
    if !exceeds(value, MAX) {
        return;
    }
    let mut stack = Vec::new();
    push(value.take(), &mut stack);
    while let Some(children) = stack.last_mut() {
        let child = match children {
            Children::Array(items) => items.next(),
            Children::Object(fields) => fields.next().map(|(_, value)| value),
        };
        if let Some(child) = child {
            push(child, &mut stack);
        } else {
            stack.pop();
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
