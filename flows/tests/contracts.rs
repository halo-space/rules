use std::collections::BTreeMap;

use flows::{Completion, Context, Message, Output, Route};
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
    let context = Context::from_variables(BTreeMap::from([("mode".to_owned(), json!("review"))]));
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
        serde_json::from_value::<Context>(context_value).unwrap(),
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
