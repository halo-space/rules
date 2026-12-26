use std::fmt::Write;

use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_path_to_error::{Path, Segment};

use super::validation;
use crate::error::{Code, Phase};
use crate::model::Raw;
use crate::{Error, expression};

mod records;

pub(super) fn read(value: &Value) -> Result<Raw, Error> {
    records::check(value)?;
    serde_path_to_error::deserialize(value).map_err(|source| {
        let path = source.path();
        let mut error = Error::new(
            Code::InvalidSchema,
            format!("invalid JSON Rule IR schema: {}", source.inner()),
        );
        let mut parts = path.iter();
        if let (Some(Segment::Map { key }), Some(Segment::Seq { index })) =
            (parts.next(), parts.next())
            && key == "rules"
            && let Some(id) = value["rules"][*index]["id"].as_str()
        {
            error = error.with_rule_id(id);
        }
        error.at(
            Phase::Compile,
            locate(value, path, &["schemaVersion", "id", "rules"]),
        )
    })
}

pub(super) fn at(error: Error, mut prefix: String) -> Error {
    if let Some(field) = error.path().filter(|path| *path != "$") {
        if !field.starts_with('[') {
            prefix.push('.');
        }
        prefix.push_str(field);
    }
    error.with_path(prefix).at(Phase::Compile, "$")
}

pub(super) fn record<T: DeserializeOwned>(
    value: &Value,
    name: &str,
    rule_id: &str,
    required: &[&str],
) -> Result<T, Error> {
    serde_path_to_error::deserialize(value).map_err(|source| {
        let path = locate(value, source.path(), required);
        validation::schema(format!("invalid {name}: {}", source.inner()), rule_id).with_path(path)
    })
}

// Serde reports a missing field on the containing record. Only inspect
// required keys at that exact location, after deserialization has failed.
fn locate(mut value: &Value, path: &Path, root: &[&str]) -> String {
    let mut result = String::new();
    let mut required = root;
    let mut parent = "";
    for part in path {
        match part {
            Segment::Map { key } => {
                field(&mut result, key);
                value = &value[key];
                parent = key;
                required = &[];
            }
            Segment::Seq { index } => {
                let _ = write!(result, "[{index}]");
                value = &value[*index];
                required = match parent {
                    "rules" => &["id", "when", "then"],
                    "vars" => &["name", "expression"],
                    "payloads" => &["name"],
                    _ => &[],
                };
            }
            Segment::Enum { .. } | Segment::Unknown => break,
        }
    }
    if let Some(object) = value.as_object()
        && let Some(key) = required.iter().find(|key| !object.contains_key(**key))
    {
        field(&mut result, key);
    }
    if result.is_empty() {
        return "$".to_owned();
    }
    result
}

fn field(path: &mut String, key: &str) {
    if expression::is_identifier(key) {
        if !path.is_empty() {
            path.push('.');
        }
        path.push_str(key);
    } else {
        let _ = write!(path, "[{}]", Value::String(key.to_owned()));
    }
}
