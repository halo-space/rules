use rules::{Command, Matched, json::encode};
use serde::Deserialize;

#[test]
fn standalone_records_reject_repeated_decoded_names() {
    for (name, escaped) in [
        ("o", "o"),
        ("o", r"\u006f"),
        ("订单", r"\u8ba2\u5355"),
        (
            "$serde_json::private::Number",
            r"\u0024serde_json::private::Number",
        ),
    ] {
        let fields = format!(
            r#"{{"{name}":{{"type":"order","id":"old"}},"{escaped}":{{"type":"order","id":"new"}}}}"#
        );
        let matched = format!(r#"{{"ruleId":"r","bindings":{fields}}}"#);
        let command = format!(r#"{{"name":"save","args":{{}},"ruleId":"r","bindings":{fields}}}"#);
        for error in [
            serde_json::from_str::<Matched>(&matched).unwrap_err(),
            serde_json::from_slice::<Command>(command.as_bytes()).unwrap_err(),
            serde_json::from_reader::<_, Command>(command.as_bytes()).unwrap_err(),
        ] {
            assert!(error.is_data());
            assert!(error.to_string().contains(name), "{error}");
            assert!(error.column() > 0);
        }
    }
}

#[test]
fn sorted_bindings_round_trip_without_reordering_record_fields() {
    let bindings = r#"{"A":{"type":"item","id":"1"},"a":{"type":"item","id":"1"}}"#;
    let matched = format!(r#"{{"ruleId":"r","bindings":{bindings}}}"#);
    let command =
        format!(r#"{{"name":"save","args":{{"id":1}},"ruleId":"r","bindings":{bindings}}}"#);
    let hit: Matched = serde_json::from_str(&matched).unwrap();
    let action: Command = serde_json::from_str(&command).unwrap();
    assert_eq!(hit.bindings, action.bindings);
    assert_eq!(encode(&hit, matched.len()).unwrap(), matched.as_bytes());
    assert_eq!(encode(&action, command.len()).unwrap(), command.as_bytes());
    let value = serde_json::to_value(&action).unwrap();
    assert_eq!(Command::deserialize(&value).unwrap(), action);
    assert_eq!(serde_json::from_value::<Command>(value).unwrap(), action);
}
