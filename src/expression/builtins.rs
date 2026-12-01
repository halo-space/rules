use chrono::DateTime;
use serde_json::{Number, Value};

use super::ast::Builtin;
use super::equality::equal_values;
use super::value::{eval_error, type_name};
use crate::error::Error;

pub(super) fn call(function: Builtin, args: &[Value]) -> Result<Value, Error> {
    let name = function.name();
    require_arity(name, args, function.arity())?;
    match function {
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
        Builtin::StringTrim => string_map(name, args, |value| {
            Ok(Value::String(value.trim().to_owned()))
        }),
        Builtin::ListContains => Ok(Value::Bool(contains(&args[0], &args[1])?)),
        Builtin::ListLength => {
            let Value::Array(values) = &args[0] else {
                return Err(type_error(name, "array", &args[0]));
            };
            count(values.len())
        }
        Builtin::DateBefore => date_binary(name, args, std::cmp::Ordering::is_lt),
        Builtin::DateAfter => date_binary(name, args, std::cmp::Ordering::is_gt),
        Builtin::DateBetween => date_between(name, args),
        Builtin::Exists | Builtin::IsMissing | Builtin::IsNull => {
            unreachable!("presence builtins require path-aware evaluation")
        }
    }
}

fn contains(collection: &Value, expected: &Value) -> Result<bool, Error> {
    let Value::Array(values) = collection else {
        return Err(type_error("list.contains", "array", collection));
    };
    for value in values {
        if equal_values(value, expected)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn string_binary(
    name: &str,
    args: &[Value],
    apply: impl FnOnce(&str, &str) -> bool,
) -> Result<Value, Error> {
    Ok(Value::Bool(apply(
        string(name, &args[0])?,
        string(name, &args[1])?,
    )))
}

fn string_map(
    name: &str,
    args: &[Value],
    apply: impl FnOnce(&str) -> Result<Value, Error>,
) -> Result<Value, Error> {
    apply(string(name, &args[0])?)
}

fn date_binary(
    name: &str,
    args: &[Value],
    check: impl FnOnce(std::cmp::Ordering) -> bool,
) -> Result<Value, Error> {
    Ok(Value::Bool(check(
        date(name, &args[0])?.cmp(&date(name, &args[1])?),
    )))
}

fn date_between(name: &str, args: &[Value]) -> Result<Value, Error> {
    let value = date(name, &args[0])?;
    let start = date(name, &args[1])?;
    let end = date(name, &args[2])?;
    Ok(Value::Bool(start <= value && value <= end))
}

fn date(name: &str, value: &Value) -> Result<DateTime<chrono::FixedOffset>, Error> {
    DateTime::parse_from_rfc3339(string(name, value)?)
        .map_err(|_| eval_error(format!("function `{name}` requires RFC 3339 timestamps")))
}

fn string<'a>(name: &str, value: &'a Value) -> Result<&'a str, Error> {
    value
        .as_str()
        .ok_or_else(|| type_error(name, "string", value))
}

fn require_arity(name: &str, args: &[Value], expected: usize) -> Result<(), Error> {
    if args.len() == expected {
        return Ok(());
    }
    Err(eval_error(format!(
        "function `{name}` expects {expected} arguments, got {}",
        args.len()
    )))
}

fn type_error(name: &str, expected: &str, value: &Value) -> Error {
    eval_error(format!(
        "function `{name}` expects {expected}, found {}",
        type_name(value)
    ))
}

fn count(value: usize) -> Result<Value, Error> {
    u64::try_from(value)
        .map(Number::from)
        .map(Value::Number)
        .map_err(|_| eval_error("collection length exceeds JSON integer range"))
}
