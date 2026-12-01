use std::collections::HashMap;

use serde_json::Value;

use crate::expression::{Scope, evaluate};
use crate::model::compiled;

pub(crate) fn eval_payloads(
    definitions: &[compiled::Payload],
) -> Result<HashMap<String, Value>, crate::Error> {
    let mut values: HashMap<String, Value> = HashMap::new();
    for definition in definitions {
        let mut scope = Scope::new();
        for (name, value) in &values {
            scope.insert(name.clone(), value.clone());
        }
        let value = evaluate(&definition.value, &scope)
            .map_err(|error| error.with_path(format!("payloads.{}", definition.name)))?;
        if let Some(type_name) = definition.type_name.as_deref()
            && !matches_payload_type(type_name, &value)
        {
            return Err(crate::Error::new(
                crate::ErrorCode::ExpressionEvaluation,
                format!(
                    "payload `{}` evaluated to an unexpected type",
                    definition.name
                ),
            )
            .with_path(format!("payloads.{}", definition.name)));
        }
        values.insert(definition.name.clone(), value);
    }
    Ok(values)
}

fn matches_payload_type(type_name: &str, value: &Value) -> bool {
    match type_name {
        "string" => value.is_string(),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "null" => value.is_null(),
        _ => false,
    }
}
