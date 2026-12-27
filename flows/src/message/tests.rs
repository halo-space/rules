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
    let error = serde_json::from_value::<Message>(untrusted).unwrap_err();
    assert!(error.to_string().contains("unknown field `bytes`"));
    let message: Message = serde_json::from_value(wire.clone()).unwrap();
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
    for invalid in [
        r#"{"payload":"longer"}"#,
        r#"["longer",{}]"#,
        r#"{"payload":"longer","metadata":{},"bytes":1}"#,
    ] {
        let mut input = Deserializer::from_str(invalid);
        Message::deserialize_in_place(&mut input, &mut message).unwrap_err();
        assert_eq!(message, Message::new(1));
        assert_eq!(message.bytes.get(), Some(&old));
        assert_eq!(message.size(old).unwrap(), old);
    }

    let mut replacement = Deserializer::from_str(r#"{"payload":"longer","metadata":{}}"#);
    Message::deserialize_in_place(&mut replacement, &mut message).unwrap();
    assert_eq!(message.bytes.get(), None);
    assert!(message.size(old).is_err());
    assert_eq!(message, Message::new("longer"));
}

fn compare(message: &Message) {
    let bytes = serde_json::to_vec(message).unwrap().len();
    assert_eq!(message.count(bytes - 1), None);
    assert_eq!(message.bytes.get(), None);
    assert_eq!(message.count(bytes), Some(bytes));
    assert_eq!(message.clone().count(usize::MAX), Some(bytes));
    assert_eq!(message.count(bytes - 1), None);
}

#[test]
fn staged_sizes_match_compact_json() {
    let controls = (0..=31).map(char::from).collect::<String>();
    for value in [
        json!(null),
        json!({}),
        json!([]),
        json!({"$serde_json::private::Number":"000"}),
        json!({"":true,"quote\"\\":[-42, false, 0.01, null, -0.0],"界":"\n"}),
        json!([0, 9, 10, 99, 100, u64::MAX, i64::MIN, 1.23e100]),
        json!([controls, "[]{}:,", "🌍", "\u{2028}"]),
    ] {
        compare(&Message::new(value.clone()));
        compare(&Message::with_metadata(
            value.clone(),
            [(String::new(), json!([{}, []])), (controls.clone(), value)].into(),
        ));
    }

    for text in [
        "-0",
        "1e0",
        "1.2300",
        "184467440737095516169999",
        "-0.001e-90",
    ] {
        compare(&Message::new(
            serde_json::from_str::<serde_json::Value>(text).unwrap(),
        ));
    }
}

#[test]
fn staged_sizes_respect_both_depth_boundaries() {
    let nested = |n| {
        (0..n).fold(json!(null), |child, i| {
            if i % 2 == 0 {
                serde_json::Value::Array(vec![child])
            } else {
                serde_json::Value::Object([("x".into(), child)].into_iter().collect())
            }
        })
    };
    let message = |payload, meta| {
        Message::with_metadata(nested(payload), [("m".into(), nested(meta))].into())
    };
    compare(&message(127, 127));
    for invalid in [message(128, 0), message(0, 128)] {
        assert_eq!(invalid.count(usize::MAX), None);
        assert_eq!(invalid.bytes.get(), None);
    }
}
