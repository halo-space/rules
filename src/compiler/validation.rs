use std::collections::HashSet;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{self, Expr};

pub(super) fn references(
    expr: &Expr,
    allowed: &HashSet<String>,
    code: ErrorCode,
    rule_id: &str,
) -> Result<(), Error> {
    reference_names(&expression::references(expr), allowed, code, rule_id)
}

pub(super) fn reference_names(
    references: &[String],
    allowed: &HashSet<String>,
    code: ErrorCode,
    rule_id: &str,
) -> Result<(), Error> {
    for reference in references {
        if !allowed.contains(reference) {
            return Err(
                Error::new(code, format!("unknown expression reference `{reference}`"))
                    .with_rule_id(rule_id.to_owned()),
            );
        }
    }
    Ok(())
}

pub(super) fn assign_target(
    target: &str,
    bindings: &HashSet<String>,
    rule_id: &str,
) -> Result<(), Error> {
    let mut parts = target.split('.');
    let binding = parts.next().unwrap_or_default();
    let path = parts.collect::<Vec<_>>();
    let targets_envelope = matches!(path.first().copied(), Some("id" | "type"));
    let data_path = path.strip_prefix(&["data"]).unwrap_or(&path);

    if !bindings.contains(binding)
        || data_path.is_empty()
        || path.iter().any(|segment| segment.is_empty())
        || targets_envelope
    {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("invalid assign target `{target}`"),
        )
        .with_rule_id(rule_id.to_owned()));
    }
    Ok(())
}

pub(super) fn object(value: Option<&Value>, name: &str, rule_id: &str) -> Result<(), Error> {
    if value.is_some_and(|value| !value.is_object()) {
        return Err(schema(format!("{name} must be an object"), rule_id));
    }
    Ok(())
}

pub(super) fn name(value: &str, name: &str, rule_id: &str) -> Result<(), Error> {
    if value.trim().is_empty() {
        return Err(schema(format!("{name} name is empty"), rule_id));
    }
    Ok(())
}

pub(super) fn schema(message: impl Into<String>, rule_id: &str) -> Error {
    Error::new(ErrorCode::InvalidSchema, message).with_rule_id(rule_id.to_owned())
}
