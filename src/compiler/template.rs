use std::collections::HashSet;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression;
use crate::limits::Limits;
use crate::model::compiled;

use super::validation;

pub(super) fn compile(
    value: &Value,
    bindings: &HashSet<String>,
    rule_id: &str,
    limits: &Limits,
) -> Result<compiled::Template, Error> {
    match value {
        Value::String(value) => compile_string(value, bindings, rule_id, limits),
        Value::Array(values) => values
            .iter()
            .map(|value| compile(value, bindings, rule_id, limits))
            .collect::<Result<Vec<_>, Error>>()
            .map(compiled::Template::Array),
        Value::Object(values) => values
            .iter()
            .map(|(key, value)| Ok((key.clone(), compile(value, bindings, rule_id, limits)?)))
            .collect::<Result<Vec<_>, Error>>()
            .map(compiled::Template::Object),
        value => Ok(compiled::Template::Value(value.clone())),
    }
}

fn compile_string(
    value: &str,
    bindings: &HashSet<String>,
    rule_id: &str,
    limits: &Limits,
) -> Result<compiled::Template, Error> {
    let trimmed = value.trim();
    if let Some(expr) = exact_expression(trimmed) {
        let expr = expression::parse(expr, limits)
            .map_err(|error| error.with_rule_id(rule_id.to_owned()))?;
        validation::references(
            &expr,
            bindings,
            ErrorCode::UnknownExpressionReference,
            rule_id,
        )?;
        return Ok(compiled::Template::Expression(expr));
    }

    let mut parts = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find("{{") {
        let (text, after_start) = rest.split_at(start);
        if text.contains("}}") {
            return Err(validation::schema(
                "unexpected template closing delimiter",
                rule_id,
            ));
        }
        if !text.is_empty() {
            parts.push(compiled::TemplatePart::Text(text.to_owned()));
        }

        let after_start = &after_start[2..];
        let Some(end) = find_closing_delimiter(after_start) else {
            return Err(validation::schema(
                "unterminated template expression",
                rule_id,
            ));
        };
        let expr = expression::parse(after_start[..end].trim(), limits)
            .map_err(|error| error.with_rule_id(rule_id.to_owned()))?;
        validation::references(
            &expr,
            bindings,
            ErrorCode::UnknownExpressionReference,
            rule_id,
        )?;
        parts.push(compiled::TemplatePart::Expression(expr));
        rest = &after_start[end + 2..];
    }

    if rest.contains("}}") {
        return Err(validation::schema(
            "unexpected template closing delimiter",
            rule_id,
        ));
    }
    if parts.is_empty() {
        return Ok(compiled::Template::Value(Value::String(value.to_owned())));
    }
    if !rest.is_empty() {
        parts.push(compiled::TemplatePart::Text(rest.to_owned()));
    }

    Ok(compiled::Template::Interpolation(parts))
}

fn exact_expression(value: &str) -> Option<&str> {
    let after_start = value.strip_prefix("{{")?;
    let end = find_closing_delimiter(after_start)?;
    (end + 2 == after_start.len()).then(|| after_start[..end].trim())
}

fn find_closing_delimiter(value: &str) -> Option<usize> {
    let mut quote = None;
    let mut escaped = false;

    for (index, ch) in value.char_indices() {
        if let Some(active_quote) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active_quote {
                quote = None;
            }
            continue;
        }

        if matches!(ch, '\'' | '"') {
            quote = Some(ch);
        } else if ch == '}' && value[index..].starts_with("}}") {
            return Some(index);
        }
    }

    None
}
