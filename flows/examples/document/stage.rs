use flows::{Error, ErrorCode, Message};
use serde_json::{Value, json};

/// Stand in for host services by recording the operations in the payload.
pub(super) fn run(name: &str, message: Message) -> Result<Message, Error> {
    let (mut payload, metadata) = message.into_parts();
    let id = metadata
        .get("document")
        .and_then(Value::as_str)
        .filter(|id| !id.trim().is_empty())
        .ok_or_else(|| Error::new(ErrorCode::InvalidMessage, "missing document ID"))?;
    let stages = payload
        .get_mut("stages")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| Error::new(ErrorCode::InvalidMessage, "expected a stages array"))?;
    stages.push(json!({"stage": name, "document": id}));
    Ok(Message::with_metadata(payload, metadata))
}
