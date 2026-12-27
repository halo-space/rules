use flows::{Completion, Message, Output};
use serde::Deserialize;
use serde_json::{Value, json};

#[test]
fn only_named_messages_are_accepted() {
    for invalid in [
        json!([1, {}]),
        json!([{"payload":1,"metadata":{}}]),
        json!(null),
        json!(true),
        json!("payload"),
        json!(1),
        json!({}),
        json!({"payload":null}),
        json!({"metadata":{}}),
        json!({"payload":1,"metadata":null}),
        json!({"payload":1,"metadata":[]}),
        json!({"payload":1,"metadata":{},"meta":2}),
        json!({"bytes":0,"metadata":{},"payload":1}),
        json!({"payload":1,"metadata":{},"$serde_json::private::Number":"1"}),
    ] {
        let wire = invalid.to_string();
        assert!(serde_json::from_str::<Message>(&wire).is_err(), "{wire}");
        assert!(Message::deserialize(&invalid).is_err(), "{wire}");
        assert!(
            serde_json::from_value::<Message>(invalid).is_err(),
            "{wire}"
        );
    }
}

#[test]
fn decoded_field_names_are_unique_and_errors_follow_source_order() {
    for (text, cause) in [
        (
            r#"{"payload":1,"pay\u006coad":2,"metadata":{}}"#,
            "duplicate field `payload`",
        ),
        (
            r#"{"metadata":{},"metad\u0061ta":{},"payload":true}"#,
            "duplicate field `metadata`",
        ),
        (
            r#"{"payload":1,"\u006deta":2,"metadata":[]}"#,
            "unknown field `meta`",
        ),
        (
            r#"{"metadata":[],"meta":2,"payload":1}"#,
            "unique field names",
        ),
        (
            r#"{"payload":{"x":1,"\u0078":2},"extra":0,"metadata":{}}"#,
            "duplicate JSON object key `x`",
        ),
        (
            r#"{"metadata":{"x":1,"\u0078":2},"payload":1}"#,
            "duplicate JSON object key `x`",
        ),
    ] {
        let error = serde_json::from_slice::<Message>(text.as_bytes()).unwrap_err();
        assert!(error.to_string().contains(cause), "{text}: {error}");
        assert!(error.column() > 0);
    }
}

#[test]
fn nested_errors_retain_the_message_path() {
    for (invalid, path) in [
        (json!([1, {}]), "completions[1].message"),
        (
            json!({"payload":1,"metadata":{},"meta":2}),
            "completions[1].message.meta",
        ),
        (
            json!({"payload":1,"metadata":false}),
            "completions[1].message.metadata",
        ),
    ] {
        let entry = json!({"node":"n","type":"unhandled","route":"out","message":invalid});
        let record = json!({"id":"f","stats":{"steps":2,"emits":1,"completions":2},
            "completions":[{"node":"n","type":"complete","message":Message::new(0)}, entry]
        });
        let text = record.to_string();
        let mut reader = serde_json::Deserializer::from_str(&text);
        let error = serde_path_to_error::deserialize::<_, Output>(&mut reader).unwrap_err();
        assert_eq!(error.path().to_string(), path, "{error}");
        assert!(error.inner().column() > 0);
        let error = serde_path_to_error::deserialize::<_, Output>(&record).unwrap_err();
        assert_eq!(error.path().to_string(), path, "{error}");
        assert!(serde_json::from_value::<Output>(record).is_err());
        for completion in [
            json!({"type":"complete","node":"n","message":invalid}),
            json!({"type":"unhandled","node":"n","route":"out","message":invalid}),
        ] {
            assert!(serde_json::from_value::<Completion>(completion).is_err());
        }
    }
}

#[test]
fn envelope_rules_stop_at_the_two_business_fields() {
    let raw =
        r#"{"metad\u0061ta":{"z":null,"bytes":[1,{}],"meta":{"payload":0}},"pay\u006coad":[1,{}]}"#;
    let message: Message = serde_json::from_reader(raw.as_bytes()).unwrap();
    let expected = Message::with_metadata(
        json!([1, {}]),
        [
            ("bytes".into(), json!([1, {}])),
            ("meta".into(), json!({"payload":0})),
            ("z".into(), Value::Null),
        ]
        .into(),
    );
    assert_eq!(message, expected);
    assert_eq!(
        serde_json::to_string(&message).unwrap(),
        r#"{"payload":[1,{}],"metadata":{"bytes":[1,{}],"meta":{"payload":0},"z":null}}"#
    );
    for payload in [
        Value::Null,
        json!(true),
        json!(1),
        json!("s"),
        json!({"metadata":[],"bytes":0}),
    ] {
        let raw = json!({"payload":payload,"metadata":{}});
        assert_eq!(Message::deserialize(&raw).unwrap(), Message::new(payload));
    }
}
