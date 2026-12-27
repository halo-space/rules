use chrono::DateTime;
use serde_json::{Number, Value};

use super::ast::Builtin;
use super::bounds::Bounds;
use super::operand::Operand;
use super::value::eval_error;
use crate::Error;

mod list;

type Args<'a> = [Operand<'a, 'a>];

pub(super) fn call<'a, 'input: 'a>(
    function: Builtin,
    values: Vec<Operand<'a, 'input>>,
    bounds: Bounds,
) -> Result<Operand<'a, 'input>, Error> {
    let name = function.name();
    let args = values.as_slice();
    require_arity(name, args, function.arity())?;
    let result = match function {
        Builtin::StringContains => string_binary(name, args, |value, part| value.contains(part)),
        Builtin::StringStartsWith => {
            string_binary(name, args, |value, prefix| value.starts_with(prefix))
        }
        Builtin::StringEndsWith => {
            string_binary(name, args, |value, suffix| value.ends_with(suffix))
        }
        Builtin::StringLength => string_map(name, args, |value| count(value.chars().count())),
        Builtin::StringLower => {
            string_map(name, args, |value| Ok(Value::String(value.to_lowercase())))
        }
        Builtin::StringUpper => {
            string_map(name, args, |value| Ok(Value::String(value.to_uppercase())))
        }
        Builtin::StringTrim => return trim(name, &args[0], bounds),
        Builtin::ListContains => list::contains(name, values),
        Builtin::ListLength => list::length(name, &args[0]),
        Builtin::DateBefore => date_binary(name, args, std::cmp::Ordering::is_lt),
        Builtin::DateAfter => date_binary(name, args, std::cmp::Ordering::is_gt),
        Builtin::DateBetween => date_between(name, args),
        Builtin::Exists | Builtin::IsMissing | Builtin::IsNull => {
            unreachable!("presence builtins require path-aware evaluation")
        }
    }?;
    bounds.checked(result).map(Operand::Owned)
}

fn trim<'a, 'input: 'a>(
    name: &str,
    value: &Operand<'a, 'input>,
    bounds: Bounds,
) -> Result<Operand<'a, 'input>, Error> {
    let text = match value {
        Operand::Local(Value::String(text)) | Operand::Input(Value::String(text)) => text.trim(),
        Operand::Text(text) => text.trim(),
        Operand::Owned(Value::String(text)) => {
            let trimmed = text.trim();
            bounds.text(trimmed)?;
            return Ok(Operand::Owned(Value::String(trimmed.to_owned())));
        }
        _ => return Err(type_error(name, "string", value)),
    };
    bounds.text(text)?;
    Ok(Operand::Text(text))
}

fn string_binary(
    name: &str,
    args: &Args<'_>,
    apply: impl FnOnce(&str, &str) -> bool,
) -> Result<Value, Error> {
    Ok(Value::Bool(apply(
        string(name, &args[0])?,
        string(name, &args[1])?,
    )))
}

fn string_map(
    name: &str,
    args: &Args<'_>,
    apply: impl FnOnce(&str) -> Result<Value, Error>,
) -> Result<Value, Error> {
    apply(string(name, &args[0])?)
}

fn date_binary(
    name: &str,
    args: &Args<'_>,
    check: impl FnOnce(std::cmp::Ordering) -> bool,
) -> Result<Value, Error> {
    Ok(Value::Bool(check(
        date(name, &args[0])?.cmp(&date(name, &args[1])?),
    )))
}

fn date_between(name: &str, args: &Args<'_>) -> Result<Value, Error> {
    let value = date(name, &args[0])?;
    let start = date(name, &args[1])?;
    let end = date(name, &args[2])?;
    Ok(Value::Bool(start <= value && value <= end))
}

fn date(name: &str, value: &Operand<'_, '_>) -> Result<DateTime<chrono::FixedOffset>, Error> {
    DateTime::parse_from_rfc3339(string(name, value)?)
        .map_err(|_| eval_error(format!("function `{name}` requires RFC 3339 timestamps")))
}

fn string<'a>(name: &str, value: &'a Operand<'a, 'a>) -> Result<&'a str, Error> {
    match value {
        Operand::Text(text) => Ok(text),
        Operand::Input(Value::String(text))
        | Operand::Local(Value::String(text))
        | Operand::Owned(Value::String(text)) => Ok(text),
        _ => Err(type_error(name, "string", value)),
    }
}

fn require_arity(name: &str, args: &[Operand<'_, '_>], expected: usize) -> Result<(), Error> {
    if args.len() == expected {
        return Ok(());
    }
    Err(eval_error(format!(
        "function `{name}` expects {expected} arguments, got {}",
        args.len()
    )))
}

fn type_error(name: &str, expected: &str, value: &Operand<'_, '_>) -> Error {
    eval_error(format!(
        "function `{name}` expects {expected}, found {}",
        value.kind()
    ))
}

fn count(value: usize) -> Result<Value, Error> {
    u64::try_from(value)
        .map(Number::from)
        .map(Value::Number)
        .map_err(|_| eval_error("collection length exceeds JSON integer range"))
}
