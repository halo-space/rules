use std::fmt::Debug;

use flows::{Message, Output, Stats};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn output() -> Value {
    json!({"id":"job","stats":{"steps":2,"emits":1,"completions":1},
           "completions":[{"type":"complete","node":"end","message":Message::new(0)}]})
}

fn failure<T: DeserializeOwned + Debug>(wire: &str, path: &str) -> serde_json::Error {
    let mut reader = serde_json::Deserializer::from_str(wire);
    let error = serde_path_to_error::deserialize::<_, T>(&mut reader).unwrap_err();
    assert_eq!(error.path().to_string(), path, "{wire}: {error}");
    error.into_inner()
}

fn check<T: DeserializeOwned + Debug>(value: &Value, path: &str) {
    failure::<T>(&value.to_string(), path);
    for error in [
        serde_path_to_error::deserialize::<_, T>(value).unwrap_err(),
        serde_path_to_error::deserialize::<_, T>(value.clone()).unwrap_err(),
    ] {
        assert_eq!(error.path().to_string(), path, "{value}: {error}");
    }
}

#[test]
fn positional_records_and_unknown_fields_keep_their_host_path() {
    let valid = output();
    let stats = &valid["stats"];
    let mut extra = valid.clone();
    extra["trace"] = Value::Null;
    for (invalid, path) in [
        (json!(["job", stats, valid["completions"]]), "[1]"),
        (extra, "[1].trace"),
    ] {
        check::<Vec<Output>>(&json!([valid, invalid]), path);
    }

    for (invalid, suffix) in [
        (json!([2, 1, 1]), ""),
        (
            json!({"steps":2,"emits":1,"completions":1,"emit":1}),
            ".emit",
        ),
        (json!({"steps":-1,"emits":1,"completions":1}), ".steps"),
        (json!({"steps":2,"emits":null,"completions":1}), ".emits"),
        (
            json!({"steps":2,"emits":1,"completions":[]}),
            ".completions",
        ),
    ] {
        check::<Vec<Stats>>(&json!([stats, invalid]), &format!("[1]{suffix}"));
        let mut item = valid.clone();
        item["stats"] = invalid;
        check::<Vec<Output>>(&json!([valid, item]), &format!("[1].stats{suffix}"));
    }
}

#[test]
fn required_fields_are_named_on_their_record() {
    for key in ["id", "stats", "completions"] {
        let mut item = output();
        item.as_object_mut().unwrap().remove(key);
        let error = failure::<Output>(&item.to_string(), ".");
        assert!(
            error
                .to_string()
                .contains(&format!("missing field `{key}`"))
        );
    }
    for key in ["steps", "emits", "completions"] {
        let mut item = output();
        item["stats"].as_object_mut().unwrap().remove(key);
        let error = failure::<Output>(&item.to_string(), "stats");
        assert!(
            error
                .to_string()
                .contains(&format!("missing field `{key}`"))
        );
    }
}

#[test]
fn invalid_keys_fail_before_their_values_at_the_original_position() {
    for (prefix, key, path, reason) in [
        (
            r#"{"id":"x","#,
            r#""tr\u0061ce""#,
            "trace",
            "unknown field `trace`",
        ),
        (
            r#"{"stats":{"steps":1,"#,
            r#""emi\u0074""#,
            "stats.emit",
            "unknown field `emit`",
        ),
        (r#"{"id":"x","#, r#""i\u0064""#, ".", "duplicate field `id`"),
        (
            r#"{"stats":{"steps":1,"#,
            r#""st\u0065ps""#,
            "stats",
            "duplicate field `steps`",
        ),
    ] {
        let error = failure::<Output>(&format!("{prefix}\n{key}:!"), path);
        assert!(error.to_string().contains(reason), "{error}");
        assert_eq!((error.line(), error.column()), (2, key.len()));
    }
}

#[test]
fn errors_follow_the_input_order_through_completion_records() {
    let first = r#"{"type":"complete","node":"end","message":{"payload":1,"metadata":{}}}"#;
    let entries = format!(r#""completions":[{first},{{"message":{{"metadata":[]}}}}]"#);
    let stats = r#""stats":{"emits":false,"extra":0}"#;
    for (wire, path) in [
        (
            format!("{{\n{entries},\n{stats}}}"),
            "completions[1].message.metadata",
        ),
        (format!("{{\n{stats},\n{entries}}}"), "stats.emits"),
    ] {
        let error = failure::<Output>(&wire, path);
        assert_eq!(error.line(), 2);
    }
}

#[test]
fn invalid_replacement_does_not_publish_partial_fields() {
    let mut item: Output = serde_json::from_value(output()).unwrap();
    let before = item.clone();
    let mut reader = serde_json::Deserializer::from_str(
        r#"{"id":"new","stats":{"steps":7,"emits":1,"completions":0,"extra":0},"completions":[]}"#,
    );
    Output::deserialize_in_place(&mut reader, &mut item).unwrap_err();
    assert_eq!(item, before);
}
