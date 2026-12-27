use serde_json::{Map, Value};

use crate::Error;
use crate::error::{Path, Phase};
use crate::model::compiled;

use super::Compiler;
use super::names::Names;
use super::validation;

pub(super) fn object(
    fields: &Map<String, Value>,
    names: &Names<'_>,
    rule_id: &str,
    compiler: &Compiler,
    path: &Path<'_>,
) -> Result<compiled::Fields, Error> {
    fields
        .iter()
        .map(|(key, value)| {
            let item = compile(value, names, rule_id, compiler, &Path::Key(path, key))?;
            Ok((key.clone(), item))
        })
        .collect()
}

fn compile(
    value: &Value,
    names: &Names<'_>,
    rule_id: &str,
    compiler: &Compiler,
    path: &Path<'_>,
) -> Result<compiled::Template, Error> {
    match value {
        Value::String(value) => compile_string(value, names, rule_id, compiler)
            .map_err(|error| path.locate(error, Phase::Compile)),
        Value::Array(values) => values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                compile(value, names, rule_id, compiler, &Path::Index(path, index))
            })
            .collect::<Result<Vec<_>, Error>>()
            .map(compiled::Template::Array),
        Value::Object(values) => {
            object(values, names, rule_id, compiler, path).map(compiled::Template::Object)
        }
        value => Ok(compiled::Template::Value(value.clone())),
    }
}

fn compile_string(
    value: &str,
    names: &Names<'_>,
    rule_id: &str,
    compiler: &Compiler,
) -> Result<compiled::Template, Error> {
    let trimmed = value.trim();
    if let Some(expr) = exact_expression(trimmed) {
        let expr = compiler
            .parse(expr)
            .map_err(|error| error.with_rule_id(rule_id.to_owned()))?;
        names.check(&expr, rule_id)?;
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
        let expr = compiler
            .parse(after_start[..end].trim())
            .map_err(|error| error.with_rule_id(rule_id.to_owned()))?;
        names.check(&expr, rule_id)?;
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
