//! Action cells use the native expression and JSON template formats.
use serde::Serialize;
use serde_json::{Value, json};

use crate::Error;

#[derive(Clone, Copy)]
pub enum Action<'a> {
    Assign(&'a str),
    Event(&'a str),
    Invoke(&'a str),
}

impl Action<'_> {
    pub fn build(self, text: &str, limit: usize, path: &str) -> Result<Option<Value>, Error> {
        let (mut action, key) = match self {
            Self::Assign(target) => {
                return Ok(Some(json!({
                    "type": "assign", "target": target, "value": text
                })));
            }
            Self::Event(name) => (json!({"type": "event", "event": name}), "payload"),
            Self::Invoke(name) => (json!({"type": "invoke", "name": name}), "args"),
        };
        match text.trim() {
            "false" => return Ok(None),
            "true" => {}
            _ => {
                template(&mut action, key, text, limit)
                    .map_err(|error| error.path(format!("{path}.{key}")))?;
            }
        }
        Ok(Some(action))
    }
}

fn template(action: &mut Value, key: &str, text: &str, limit: usize) -> Result<(), Error> {
    // Check transport depth in context while the originating cell is still known.
    #[derive(Serialize)]
    struct Fragment<'a> {
        rules: [Rule<'a>; 1],
    }
    #[derive(Serialize)]
    struct Rule<'a> {
        then: [&'a Value; 1],
    }

    let value = rules::json::decode(text, limit)?;
    if !value.is_object() {
        return Err(Error::new("expected a template object or boolean switch"));
    }
    action[key] = value;
    let fragment = Fragment {
        rules: [Rule { then: [action] }],
    };
    rules::json::encode(&fragment, limit)?;
    Ok(())
}
