use std::collections::HashSet;

use crate::error::{Error, ErrorCode};
use crate::model::compiled::{Step, Target};

pub(super) fn parse(path: &str, bindings: &HashSet<String>) -> Result<Target, Error> {
    let invalid = || {
        Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("invalid assign target `{path}`"),
        )
    };
    let (binding, fields) = path.split_once('.').ok_or_else(invalid)?;
    if !bindings.contains(binding) {
        return Err(invalid());
    }
    let mut steps = Vec::new();
    for (position, part) in fields.split('.').enumerate() {
        let mut parts = part.split('[');
        let field = parts.next().ok_or_else(invalid)?;
        if field.is_empty() || field.contains(']') || field.trim() != field {
            return Err(invalid());
        }
        if position == 0 && matches!(field, "id" | "type") {
            return Err(invalid());
        }
        if position == 0 && field == "data" {
            if part != "data" {
                return Err(invalid());
            }
            continue;
        }
        steps.push(Step::Field(field.to_owned()));
        for part in parts {
            let digits = part.strip_suffix(']').ok_or_else(invalid)?;
            if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(invalid());
            }
            let index = digits.parse().map_err(|_| invalid())?;
            steps.push(Step::Index(index));
        }
    }
    if steps.is_empty() {
        return Err(invalid());
    }
    Ok(Target {
        binding: binding.to_owned(),
        path: path.to_owned(),
        steps,
    })
}
