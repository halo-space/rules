use flows::error::{Info, Join};
use serde_json::{Value, json};

fn failure(text: &str, expected: &str) -> serde_json::Error {
    let mut input = serde_json::Deserializer::from_str(text);
    let error = serde_path_to_error::deserialize::<_, Info>(&mut input).unwrap_err();
    assert_eq!(error.path().to_string(), expected, "{text}: {error}");
    if expected != "." {
        assert!(error.inner().column() > 0, "{error}");
    }
    error.into_inner()
}

fn check(text: &str, expected: &str) {
    failure(text, expected);
    let value: Value = serde_json::from_str(text).unwrap();
    for error in [
        serde_path_to_error::deserialize::<_, Info>(&value).unwrap_err(),
        serde_path_to_error::deserialize::<_, Info>(value).unwrap_err(),
    ] {
        assert_eq!(error.path().to_string(), expected, "{text}: {error}");
    }
}

#[test]
fn rule_causes_keep_the_entire_field_path() {
    let valid = json!({"code":"component_execution","message":"failed","source":{
        "code":"invalid_fact","message":"bad fact","location":{"phase":"fact","path":"facts[0]"}
    }});
    for (parent, key, path) in [
        ("", "sourcee", "sourcee"),
        ("/source", "ruleID", "source.ruleID"),
        ("/source/location", "column", "source.location.column"),
    ] {
        let mut invalid = valid.clone();
        invalid.pointer_mut(parent).unwrap()[key] = json!(null);
        check(&invalid.to_string(), path);
    }
    for (pointer, value, path) in [
        (
            "/source/location/phase",
            json!("typo"),
            "source.location.phase",
        ),
        ("/source/location/path", json!(1), "source.location.path"),
        ("/source/location", json!(["fact", "x"]), "source.location"),
        (
            "/source",
            json!(["invalid_fact", "bad", null, null, null]),
            "source",
        ),
    ] {
        let mut invalid = valid.clone();
        *invalid.pointer_mut(pointer).unwrap() = value;
        check(&invalid.to_string(), path);
    }
    check(
        r#"["component_execution","fail",null,null,null,null,null]"#,
        ".",
    );
}

fn joined(record: &str) -> String {
    format!(r#"{{"code":"join","message":"failed","join":{record}}}"#)
}

#[test]
fn join_diagnostics_keep_keys_and_indexes_in_either_order() {
    for (kind, data, path) in [
        (
            "input",
            r#"{"node":"left","step":2,"stepp":1}"#,
            "join.data.stepp",
        ),
        ("input", r#"{"node":"left","step":false}"#, "join.data.step"),
        ("missing", r#"["right",5]"#, "join.data[1]"),
    ] {
        for record in [
            format!(r#"{{"type":"{kind}","data":{data}}}"#),
            format!(r#"{{"data":{data},"type":"{kind}"}}"#),
        ] {
            check(&joined(&record), path);
        }
    }
    check(
        &joined(r#"{"type":"missing","data":[],"extra":1}"#),
        "join.extra",
    );
    check(&joined(r#"["input",{"node":"left","step":1}]"#), "join");
    check(&joined(r#"{"type":"misssing","data":[]}"#), "join.type");
    check(&joined(r#"{"typo":"input","data":[]}"#), "join.typo");
    // With the tag first, a positional array already has the wrong shape.
    failure(
        &joined(r#"{"type":"input","data":["left",1]}"#),
        "join.data",
    );
    // Until the tag arrives, only an array of missing names could be valid.
    check(
        &joined(r#"{"data":["left",1],"type":"input"}"#),
        "join.data[1]",
    );
}

#[test]
fn the_second_join_field_reports_a_conflict() {
    for (kind, data) in [
        ("input", r#"["left"]"#),
        ("missing", r#"{"node":"left","step":2}"#),
    ] {
        let first = joined(&format!(r#"{{"type":"{kind}","data":{data}}}"#));
        let last = joined(&format!(r#"{{"data":{data},"type":"{kind}"}}"#));
        failure(&first, "join.data");
        failure(&last, "join.type");
        // A Value may reorder fields. The last field in the actual input reveals the conflict.
        for wire in [first, last] {
            let value: Value = serde_json::from_str(&wire).unwrap();
            let key = value["join"]
                .as_object()
                .unwrap()
                .keys()
                .next_back()
                .unwrap();
            check(&value.to_string(), &format!("join.{key}"));
        }
    }
}

#[test]
fn missing_and_duplicate_keys_report_the_containing_record() {
    for (raw, path, field) in [
        (r#""source":null,"source":null"#, ".", "source"),
        (
            r#""source":{"code":"invalid_fact","message":"bad","location":{"phase":"fact"}}"#,
            "source.location",
            "path",
        ),
        (
            r#""source":{"code":"invalid_fact","message":"bad","ruleId":"x","ruleId":"y"}"#,
            "source",
            "ruleId",
        ),
        (
            r#""join":{"type":"missing","type":"input","data":[]}"#,
            "join",
            "type",
        ),
        (
            r#""join":{"data":[],"type":"missing","data":[]}"#,
            "join",
            "data",
        ),
        (
            r#""join":{"data":{"node":"n","step":1,"step":2},"type":"input"}"#,
            "join.data",
            "step",
        ),
        (
            r#""join":{"type":"input","data":{"step":2}}"#,
            "join.data",
            "node",
        ),
    ] {
        let text = format!("{{\"code\":\"join\",\"message\":\"m\",\n{raw}}}");
        let error = failure(&text, path);
        assert!(error.to_string().contains(field), "{error}");
        assert_eq!(error.line(), 2);
    }
}

#[test]
fn join_output_stays_ordered_when_data_precedes_the_tag() {
    for (kind, data, expected) in [
        (
            "input",
            r#"{"step":3,"node":"left"}"#,
            r#"{"type":"input","data":{"node":"left","step":3}}"#,
        ),
        (
            "missing",
            r#"["right","left"]"#,
            r#"{"type":"missing","data":["right","left"]}"#,
        ),
    ] {
        let wire = format!(r#"{{"data":{data},"type":"{kind}"}}"#);
        let join: Join = serde_json::from_str(&wire).unwrap();
        let info: Info = serde_json::from_str(&joined(&wire)).unwrap();
        assert_eq!(info.join(), Some(&join));
        assert_eq!(serde_json::to_string(&join).unwrap(), expected);
    }
}
