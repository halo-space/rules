use flows::{Completion, Message, Output, Route};
use serde_json::{Value, json};

fn output(entry: &str) -> String {
    format!(
        r#"{{"id":"f","stats":{{"steps":2,"emits":1,"completions":2}},"completions":[
            {{"type":"complete","node":"a","message":{{"payload":0,"metadata":{{}}}}}},
            {entry}]}}"#
    )
}

fn failure(entry: &str, path: &str) -> serde_json::Error {
    let wire = output(entry);
    let mut reader = serde_json::Deserializer::from_str(&wire);
    let error = serde_path_to_error::deserialize::<_, Output>(&mut reader).unwrap_err();
    assert_eq!(error.path().to_string(), path, "{entry}: {error}");
    assert!(error.inner().line() >= 3, "{error}");
    error.into_inner()
}

fn check(entry: &Value, path: &str) {
    let text = entry.to_string();
    failure(&text, path);
    let value: Value = serde_json::from_str(&output(&text)).unwrap();
    for error in [
        serde_path_to_error::deserialize::<_, Output>(&value).unwrap_err(),
        serde_path_to_error::deserialize::<_, Output>(value).unwrap_err(),
    ] {
        assert_eq!(error.path().to_string(), path, "{entry}: {error}");
    }
}

#[test]
fn only_named_records_and_known_fields_are_accepted() {
    let message = Message::new(1);
    for positional in [
        json!(["complete", "n", message]),
        json!(["unhandled", "n", "out", message]),
    ] {
        check(&positional, "completions[1]");
    }
    for kind in ["complete", "unhandled"] {
        let mut entry = json!({"node":"n","message":message,"type":kind});
        if kind == "unhandled" {
            entry["route"] = json!("out");
        }
        entry["extra"] = json!(1);
        check(&entry, "completions[1].extra");
        entry.as_object_mut().unwrap().remove("extra");
        for field in ["type", "node", "message"] {
            let mut missing = entry.clone();
            missing.as_object_mut().unwrap().remove(field);
            let error = failure(&missing.to_string(), "completions[1]");
            assert!(error.to_string().contains(field), "{error}");
        }
    }
    for tag in [
        json!("other"),
        json!({"complete":null}),
        json!(0),
        Value::Null,
    ] {
        check(
            &json!({"node":"n","message":message,"type":tag}),
            "completions[1].type",
        );
    }
}

#[test]
fn invalid_routes_keep_their_field_even_before_the_tag() {
    for route in [
        Value::Null,
        json!(false),
        json!(3),
        json!([]),
        json!({}),
        json!(""),
        json!("   "),
        json!(" retry"),
        json!("retry "),
        json!("retry\n"),
    ] {
        let entry = json!({"route":route,"node":"n","message":Message::new(0),"type":"unhandled"});
        check(&entry, "completions[1].route");
        let raw = format!(r#"{{"type":"unhandled","route":{route},"message":false}}"#);
        failure(&raw, "completions[1].route");
    }
    let missing = json!({"node":"n","message":Message::new(0),"type":"unhandled"});
    let error = failure(&missing.to_string(), "completions[1]");
    assert!(
        error.to_string().contains("missing field `route`"),
        "{error}"
    );
}

#[test]
fn the_first_invalid_value_keeps_its_source_position() {
    let route = r#""route":" retry""#;
    let message = r#""message":{"metadata":false,"payload":1}"#;
    let entry = format!("{{\n{route},\n{message},\"type\":\"unhandled\",\"node\":\"n\"}}");
    let error = failure(&entry, "completions[1].route");
    assert_eq!((error.line(), error.column()), (4, route.len()));

    let reversed = format!("{{\n{message},\n{route},\"type\":\"unhandled\",\"node\":\"n\"}}");
    let error = failure(&reversed, "completions[1].message.metadata");
    assert_eq!(error.line(), 4);
}

#[test]
fn conflicts_point_to_the_field_that_reveals_them() {
    for (entry, path) in [
        (
            r#"{"type":"complete","route":"out"}"#,
            "completions[1].route",
        ),
        (
            r#"{"route":"out","type":"complete"}"#,
            "completions[1].type",
        ),
        (
            r#"{"type":"complete","route":null}"#,
            "completions[1].route",
        ),
    ] {
        let error = failure(entry, path);
        assert!(error.to_string().contains("route"), "{error}");
    }
}

#[test]
fn rejected_keys_fail_before_their_values() {
    for (first, key, field) in [
        (r#""type":"complete""#, r#""t\u0079pe""#, "type"),
        (r#""node":"a""#, r#""n\u006fde""#, "node"),
        (r#""route":"a""#, r#""rou\u0074e""#, "route"),
        (
            r#""message":{"payload":0,"metadata":{}}"#,
            r#""mess\u0061ge""#,
            "message",
        ),
        (r#""type":"unhandled""#, r#""\u0065xtra""#, "extra"),
        (r#""type":"complete""#, r#""r\u006fute""#, "route"),
    ] {
        let text = format!("{{{first},\n{key}:!}}");
        let error = failure(&text, &format!("completions[1].{field}"));
        assert!(error.is_data(), "{error}");
        assert_eq!((error.line(), error.column()), (4, key.len()));
    }
}

#[test]
fn valid_records_keep_the_message_and_wire_order() {
    let data = r#"{"payload":{"$serde_json::private::Number":"21"},"metadata":{"route":[1,null]}}"#;
    let message: Message = serde_json::from_str(data).unwrap();
    assert_eq!(message.payload()["$serde_json::private::Number"], "21");
    for (entry, expected, wire) in [
        (
            format!(r#"{{"message":{data},"node":"n","type":"complete"}}"#),
            Completion::Complete {
                node: "n".into(),
                message: message.clone(),
            },
            format!(r#"{{"type":"complete","node":"n","message":{data}}}"#),
        ),
        (
            format!(r#"{{"rou\u0074e":"out","message":{data},"node":"n","type":"unhandled"}}"#),
            Completion::Unhandled {
                node: "n".into(),
                route: Route::new("out").unwrap(),
                message,
            },
            format!(r#"{{"type":"unhandled","node":"n","route":"out","message":{data}}}"#),
        ),
    ] {
        let actual: Completion = serde_json::from_str(&entry).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(serde_json::to_string(&actual).unwrap(), wire);
        assert_eq!(
            rules::json::encode(&actual, wire.len()).unwrap(),
            wire.as_bytes()
        );
        assert_eq!(
            serde_json::from_value::<Completion>(serde_json::to_value(&expected).unwrap()).unwrap(),
            expected
        );
    }
}
