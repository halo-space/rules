use serde_json::Value;

use crate::error::Error;
use crate::expression::{Scope, evaluate};
use crate::model::compiled;

pub(super) fn object(
    template: Option<&compiled::Template>,
    scope: &Scope<'_>,
) -> Result<Value, Error> {
    match template {
        Some(template) => render(template, scope),
        None => Ok(Value::Object(serde_json::Map::new())),
    }
}

fn render(template: &compiled::Template, scope: &Scope<'_>) -> Result<Value, Error> {
    match template {
        compiled::Template::Value(value) => Ok(value.clone()),
        compiled::Template::Expression(expr) => evaluate(expr, scope),
        compiled::Template::Interpolation(parts) => {
            let mut rendered = String::new();
            for part in parts {
                match part {
                    compiled::TemplatePart::Text(text) => rendered.push_str(text),
                    compiled::TemplatePart::Expression(expr) => {
                        let value = evaluate(expr, scope)?;
                        rendered.push_str(&template_value_to_string(&value));
                    }
                }
            }
            Ok(Value::String(rendered))
        }
        compiled::Template::Array(values) => values
            .iter()
            .map(|value| render(value, scope))
            .collect::<Result<Vec<_>, Error>>()
            .map(Value::Array),
        compiled::Template::Object(values) => values
            .iter()
            .map(|(key, value)| Ok((key.clone(), render(value, scope)?)))
            .collect::<Result<serde_json::Map<_, _>, Error>>()
            .map(Value::Object),
    }
}

fn template_value_to_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => value.clone(),
        Value::Array(_) | Value::Object(_) => value.to_string(),
    }
}
