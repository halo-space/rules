use std::fmt::Write;

use serde_json::Value;
use serde_path_to_error::{Path, Segment};

use super::Definition;
use crate::{Error, error::Code};

pub(crate) fn read(value: &Value) -> Result<Definition, Error> {
    serde_path_to_error::deserialize(value).map_err(|source| {
        let path = source.path();
        let mut error = Error::new(
            Code::InvalidJson,
            format!("invalid flow JSON: {}", source.inner()),
        );
        let mut parts = path.iter();
        if let (Some(Segment::Map { key }), Some(Segment::Seq { index })) =
            (parts.next(), parts.next())
            && key == "nodes"
            && let Some(id) = value["nodes"][*index]["id"].as_str()
        {
            error = error.at_node(id);
        }
        error.at(locate(value, path, &["id", "entry", "nodes"]))
    })
}

pub(crate) fn locate(mut value: &Value, path: &Path, root: &[&str]) -> String {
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
                    "nodes" => &["id", "kind"],
                    "edges" => &["from", "to", "route"],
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
    let mut bytes = key.bytes();
    if bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        if !path.is_empty() {
            path.push('.');
        }
        path.push_str(key);
    } else {
        let _ = write!(path, "[{}]", Value::String(key.to_owned()));
    }
}
