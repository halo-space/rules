use std::fmt::Debug;

use rules::{Command, Decision, Event, FactRef, Matched, Stats, Update, json::encode};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::reject;

fn record<T: DeserializeOwned + Serialize + Debug + PartialEq>(wire: &str, positional: &Value) {
    let valid: T = serde_json::from_str(wire).unwrap();
    assert_eq!(encode(&valid, wire.len()).unwrap(), wire.as_bytes());
    let mut input: Value = serde_json::from_str(wire).unwrap();
    assert_eq!(T::deserialize(&input).unwrap(), valid);
    input["amount"] = json!(42);
    reject::<T>(&input);
    reject::<T>(positional);
}

#[test]
fn standalone_records_require_named_fields_and_keep_output_order() {
    record::<FactRef>(r#"{"type":"order","id":"a"}"#, &json!(["order", "a"]));
    record::<Matched>(r#"{"ruleId":"r","bindings":{}}"#, &json!(["r", {}]));
    record::<Command>(
        r#"{"name":"pay","args":{},"ruleId":"r","bindings":{}}"#,
        &json!(["pay", {}, "r", {}]),
    );
    record::<Event>(
        r#"{"ruleId":"r","name":"paid","payload":{}}"#,
        &json!(["r", "paid", {}]),
    );
    record::<Update>(
        r#"{"factType":"order","id":"a","path":"o.list","value":[1,null]}"#,
        &json!(["order", "a", "o.list", [1, null]]),
    );
    let stats = r#"{"rules":0,"patterns":0,"visits":0,"bindings":0,"hits":0,"selected":0,"actions":0,"events":0,"commands":0,"updates":0}"#;
    record::<Stats>(stats, &json!([0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    let decision = format!(
        r#"{{"id":"d","version":null,"matched":[],"events":[],"updates":[],"commands":[],"facts":[],"stats":{stats}}}"#
    );
    record::<Decision>(
        &decision,
        &json!(["d", null, [], [], [], [], [], Stats::default()]),
    );
}

#[test]
fn object_fields_preserve_business_keys_and_numbers() {
    let number = if cfg!(feature = "precision") {
        "18446744073709551617001"
    } else {
        "18446744073709551615"
    };
    let wide: Value = serde_json::from_str(number).unwrap();
    assert_eq!(wide.to_string(), number);
    reject::<Command>(&json!({"name":"pay","args":wide,"ruleId":"r","bindings":{}}));
    reject::<Event>(&json!({"ruleId":"r","name":"paid","payload":wide}));

    let key = "$serde_json::private::Number";
    let data = json!({(key):"21","z":[wide,{"amount":42}],"a":null});
    let command = json!({"bindings":{},"ruleId":"r","args":data,"name":"pay"});
    let event = json!({"payload":data,"name":"paid","ruleId":"r"});
    let text = command.to_string().replace('$', r"\u0024");
    let action: Command = serde_json::from_reader(text.as_bytes()).unwrap();
    let emitted: Event = serde_json::from_slice(&serde_json::to_vec(&event).unwrap()).unwrap();
    assert_eq!(action.args.to_string(), data.to_string());
    assert_eq!(emitted.payload.to_string(), data.to_string());
    assert_eq!(Command::deserialize(&command).unwrap(), action);
    assert_eq!(serde_json::from_value::<Event>(event).unwrap(), emitted);
    assert_eq!(action.args[key], "21");
    assert_eq!(emitted.payload["z"][0].to_string(), number);
}

#[test]
fn unescaped_duplicate_business_keys_remain_errors() {
    let data = r#"{"a":1,"\u0061":2}"#;
    let command = format!(r#"{{"name":"pay","args":{data},"ruleId":"r","bindings":{{}}}}"#);
    let event = format!(r#"{{"ruleId":"r","name":"paid","payload":{data}}}"#);
    for error in [
        serde_json::from_str::<Command>(&command).unwrap_err(),
        serde_json::from_str::<Event>(&event).unwrap_err(),
    ] {
        assert!(
            error.to_string().contains("duplicate JSON object key"),
            "{error}"
        );
    }
}
