use std::collections::BTreeMap;

use flows::{Completion, Message, Output, Route, Vars};
use serde_json::json;

#[test]
fn boundary_values_round_trip() {
    let message = Message::with_metadata(
        json!({"document": "doc-1"}),
        BTreeMap::from([
            ("tenant".to_owned(), json!("tenant-a")),
            ("request".to_owned(), json!("req-1")),
        ]),
    );
    let context = Vars::from(BTreeMap::from([("mode".to_owned(), json!("review"))]));
    let completion = Completion::Complete {
        node: "store".to_owned(),
        message: message.clone(),
    };
    let completion_value = serde_json::to_value(&completion).expect("completion should serialize");
    let output_value = json!({
        "id": "documents",
        "stats": {
            "steps": 1,
            "emits": 1,
            "completions": 1,
        },
        "completions": [completion_value],
    });

    let message_value = serde_json::to_value(&message).expect("message should serialize");
    let context_value = serde_json::to_value(&context).expect("context should serialize");
    let output: Output =
        serde_json::from_value(output_value.clone()).expect("output should deserialize");

    assert_eq!(
        serde_json::from_value::<Message>(message_value).unwrap(),
        message
    );
    assert_eq!(
        serde_json::from_value::<Vars>(context_value).unwrap(),
        context
    );
    assert_eq!(serde_json::to_value(output).unwrap(), output_value);
}

#[test]
fn route_deserialization_reuses_label_validation() {
    let route: Route = serde_json::from_value(json!("matched")).expect("route should deserialize");
    assert_eq!(route.as_str(), "matched");

    for invalid in [json!(""), json!(" matched"), json!("matched ")] {
        serde_json::from_value::<Route>(invalid).expect_err("invalid route should fail");
    }
}

#[test]
fn unhandled_requires_a_valid_route_even_when_the_tag_arrives_last() {
    let raw = json!({"node":"n","message":{"payload":null,"metadata":{}},"type":"unhandled"});
    assert!(serde_json::from_value::<Completion>(raw.clone()).is_err());
    for invalid in [
        json!(null),
        json!(false),
        json!(""),
        json!(" retry"),
        json!("retry "),
    ] {
        let mut entry = raw.clone();
        entry["route"] = invalid;
        assert!(serde_json::from_value::<Completion>(entry).is_err());
    }
    for text in [
        r#"{"node":"n","message":{"payload":1,"metadata":{}},"type":"other"}"#,
        r#"{"node":"n","message":{"payload":1,"metadata":{}},"type":"complete","type":"complete"}"#,
        r#"{"node":"n","message":{"payload":1,"metadata":{}},"type":{"complete":null}}"#,
    ] {
        assert!(serde_json::from_str::<Completion>(text).is_err());
    }
}

#[test]
fn completions_read_messages_directly_in_both_record_forms() {
    let payload = json!({"$serde_json::private::Number":"21"});
    let message = Message::new(payload);
    let entries = [
        (
            json!(["complete", "n", message]),
            Completion::Complete {
                node: "n".into(),
                message: message.clone(),
            },
        ),
        (
            json!(["unhandled", "n", "ok", message]),
            Completion::Unhandled {
                node: "n".into(),
                route: Route::new("ok").unwrap(),
                message,
            },
        ),
    ];
    for (wire, expected) in entries {
        assert_eq!(
            serde_json::from_value::<Completion>(wire).unwrap(),
            expected
        );
        let wire = serde_json::to_string(&expected).unwrap();
        assert_eq!(serde_json::from_str::<Completion>(&wire).unwrap(), expected);
    }
}
