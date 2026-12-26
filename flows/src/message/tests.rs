use serde::Deserialize;
use serde_json::{Deserializer, json};

use super::Message;

#[test]
fn only_complete_checks_survive_a_clone() {
    let message = Message::with_metadata(json!([1]), [("k".into(), json!([]))].into());
    let bytes = serde_json::to_vec(&message).unwrap().len();
    assert!(message.size(bytes - 1).is_err());
    assert_eq!(message.bytes.get(), None);
    assert_eq!(message.size(bytes).unwrap(), bytes);
    assert_eq!(message.clone().bytes.get(), Some(&bytes));
    let (payload, fields) = message.into_parts();
    let rebuilt = Message::with_metadata(payload, fields);
    assert_eq!(rebuilt.bytes.get(), None);
}

#[test]
fn measurements_are_private() {
    let wire = json!({"payload":[1,2],"metadata":{"id":"a"}});
    let mut untrusted = wire.clone();
    untrusted["bytes"] = json!(1);
    let message: Message = serde_json::from_value(untrusted).unwrap();
    assert_eq!(message.bytes.get(), None);
    let fresh = message.clone();
    let size = serde_json::to_vec(&wire).unwrap().len();
    assert_eq!(message.size(size).unwrap(), size);
    assert_eq!(message, fresh);
    assert_eq!(format!("{message:?}"), format!("{fresh:?}"));
    assert_eq!(serde_json::to_value(&message).unwrap(), wire);
    let decoded: Message = serde_json::from_slice(&serde_json::to_vec(&message).unwrap()).unwrap();
    assert_eq!(decoded, message);
    assert_eq!(decoded.bytes.get(), None);
}

#[test]
fn in_place_decode_replaces_the_whole_message() {
    let mut message = Message::new(1);
    let old = message.size(usize::MAX).unwrap();
    let mut incomplete = Deserializer::from_str(r#"{"payload":"longer"}"#);
    Message::deserialize_in_place(&mut incomplete, &mut message).unwrap_err();
    assert_eq!(message, Message::new(1));
    assert_eq!(message.size(old).unwrap(), old);

    let mut replacement = Deserializer::from_str(r#"{"payload":"longer","metadata":{}}"#);
    Message::deserialize_in_place(&mut replacement, &mut message).unwrap();
    assert_eq!(message.bytes.get(), None);
    assert!(message.size(old).is_err());
    assert_eq!(message, Message::new("longer"));
}
