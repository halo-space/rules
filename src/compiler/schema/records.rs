use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};

// Serde accepts positional arrays for named structs. Inspect only declaration
// lists, leaving their field types and required keys to the schema decoder.
pub(super) fn check(value: &Value) -> Result<(), Error> {
    if !value.is_object() {
        return Err(expected("$"));
    }
    if let Some(index) = non_object(&value["payloads"]) {
        return Err(expected(format!("payloads[{index}]")));
    }
    let Some(rules) = value["rules"].as_array() else {
        return Ok(());
    };
    for (index, rule) in rules.iter().enumerate() {
        if !rule.is_object() {
            return Err(expected(format!("rules[{index}]")));
        }
        for field in ["vars", "when", "then"] {
            let Some(item) = non_object(&rule[field]) else {
                continue;
            };
            let mut error = expected(format!("rules[{index}].{field}[{item}]"));
            if let Some(id) = rule["id"].as_str() {
                error = error.with_rule_id(id.to_owned());
            }
            return Err(error);
        }
    }
    Ok(())
}

fn non_object(value: &Value) -> Option<usize> {
    value.as_array()?.iter().position(|item| !item.is_object())
}

fn expected(path: impl Into<String>) -> Error {
    Error::new(Code::InvalidSchema, "expected a JSON object").at(Phase::Compile, path)
}
