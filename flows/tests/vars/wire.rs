use flows::Vars;
use serde::Deserialize;
use serde_json::{Value, json};

fn failure(text: &str, path: &str) -> serde_json::Error {
    let mut reader = serde_json::Deserializer::from_str(text);
    let error = serde_path_to_error::deserialize::<_, Vars>(&mut reader).unwrap_err();
    assert_eq!(error.path().to_string(), path, "{error}");
    error.into_inner()
}

#[test]
fn only_the_named_variables_object_is_accepted() {
    for (entry, path) in [
        (json!([{"tenant":"a"}]), "[1]"),
        (json!([{"variables":{}}]), "[1]"),
        (json!({}), "[1]"),
        (json!({"tenant":"a"}), "[1].tenant"),
        (json!({"variables":{},"tenant":"a"}), "[1].tenant"),
        (json!({"variables":null}), "[1].variables"),
        (json!({"variables":[1,{}]}), "[1].variables"),
        (json!({"variables":true}), "[1].variables"),
    ] {
        let input = json!([{"variables":{}},entry]);
        let wire = input.to_string();
        let mut reader = serde_json::Deserializer::from_str(&wire);
        for error in [
            serde_path_to_error::deserialize::<_, Vec<Vars>>(&mut reader).unwrap_err(),
            serde_path_to_error::deserialize::<_, Vec<Vars>>(&input).unwrap_err(),
            serde_path_to_error::deserialize::<_, Vec<Vars>>(input).unwrap_err(),
        ] {
            assert_eq!(error.path().to_string(), path, "{wire}: {error}");
        }
    }
}

#[test]
fn rejected_keys_keep_their_original_position_and_precede_their_values() {
    for (prefix, key, path, reason) in [
        (
            r#"{"variables":{},"#,
            r#""ten\u0061nt""#,
            "tenant",
            "unknown field",
        ),
        (
            r#"{"variables":{},"#,
            r#""varia\u0062les""#,
            ".",
            "duplicate field",
        ),
        (
            r#"{"variables":{"x":1,"#,
            r#""\u0078""#,
            "variables",
            "duplicate JSON object key",
        ),
        (
            r#"{"variables":{"rows":[{"x":1,"#,
            r#""\u0078""#,
            "variables.rows[0]",
            "duplicate JSON object key",
        ),
    ] {
        let error = failure(&format!("{prefix}\n{key}:!"), path);
        assert!(error.to_string().contains(reason), "{error}");
        assert_eq!((error.line(), error.column()), (2, key.len()));
    }
    let first = failure(r#"{"variables":null,"tenant":"a"}"#, "variables");
    assert!(first.to_string().contains("unique field names"), "{first}");
}

#[test]
fn invalid_replacement_keeps_the_original_table() {
    let mut vars: Vars = serde_json::from_str(r#"{"variables":{"tenant":"a"}}"#).unwrap();
    let mut reader = serde_json::Deserializer::from_str(r#"{"variables":{},"tenant":"b"}"#);
    Vars::deserialize_in_place(&mut reader, &mut vars).unwrap_err();
    assert_eq!(vars.get("tenant"), Some(&json!("a")));

    let mut reader = serde_json::Deserializer::from_str(r#"{"varia\u0062les":{"variables":null}}"#);
    Vars::deserialize_in_place(&mut reader, &mut vars).unwrap();
    assert_eq!(vars.get("tenant"), None);
    assert_eq!(vars.get("variables"), Some(&Value::Null));
}
