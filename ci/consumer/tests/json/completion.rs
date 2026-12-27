use flows::{Completion, Message, Output};
use serde::Deserialize;
use serde_json::json;

use super::reject;

#[test]
fn malformed_completions_fail_alone_and_inside_outputs() {
    let message = Message::new(1);
    let valid = json!({"type":"complete","node":"n","message":message});
    for invalid in [
        json!(["complete", "n", message]),
        json!(["unhandled", "n", "out", message]),
        json!({"node":"n","type":"complete","message":message,"extra":1}),
        json!({"node":"n","type":"unhandled","message":message,"route":"out","extra":1}),
        json!({"type":"complete","node":"n","message":message,"route":"out"}),
        json!({"route":null,"node":"n","message":message,"type":"complete"}),
        json!({"node":"n","message":message,"type":"unhandled"}),
        json!({"route":" ","node":"n","message":message,"type":"unhandled"}),
        json!({"type":"unhandled","route":1,"node":"n","message":message}),
    ] {
        reject::<Completion>(&invalid);
        reject::<Output>(&json!({
            "id":"f", "stats":{"steps":2,"emits":1,"completions":2},
            "completions":[valid,invalid]
        }));
    }
}

#[test]
fn business_keys_and_numbers_survive_reordered_records() {
    let number = if cfg!(feature = "precision") {
        "18446744073709551617001"
    } else {
        "18446744073709551615"
    };
    let data = format!(
        r#"{{"payload":{{"$serde_json::private::Number":"21","route":[{number}]}},"metadata":{{"message":{{"type":"custom"}},"type":{number}}}}}"#
    );
    let expected = [
        format!(r#"{{"type":"complete","node":"end","message":{data}}}"#),
        format!(r#"{{"type":"unhandled","node":"end","route":"later","message":{data}}}"#),
    ];
    let escaped = data.replace('$', r"\u0024");
    for (input, wire) in [
        format!(r#"{{"message":{escaped},"node":"end","type":"complete"}}"#),
        format!(r#"{{"route":"later","message":{escaped},"type":"unhandled","node":"end"}}"#),
    ]
    .into_iter()
    .zip(expected)
    {
        let record: Completion = serde_json::from_slice(input.as_bytes()).unwrap();
        assert_eq!(
            rules::json::encode(&record, wire.len()).unwrap(),
            wire.as_bytes()
        );
        assert_eq!(
            record.message().payload()["$serde_json::private::Number"],
            "21"
        );
        assert_eq!(record.message().payload()["route"][0].to_string(), number);
        assert_eq!(record.message().metadata()["type"].to_string(), number);
        let value = serde_json::to_value(&record).unwrap();
        assert_eq!(Completion::deserialize(&value).unwrap(), record);
        assert_eq!(serde_json::from_value::<Completion>(value).unwrap(), record);
    }
}
