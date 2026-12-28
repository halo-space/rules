use super::*;

fn invalid(suite: &str, message: &str) {
    let output = invoke("{", suite);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains(message), "expected {message:?} in {error}");
}

#[test]
fn reject_empty_ambiguous_and_malformed_assertions() {
    for (expect, message) in [
        (json!({}), "at least one assertion"),
        (json!({"mached":[]}), ".mached"),
        (json!({"events":null}), ".events"),
        (
            json!({"error":{"code":"invalid_json"},"events":[]}),
            ".events",
        ),
        (json!({"error":{}}), ".error.code"),
        (json!({"error":{"code":"made_up"}}), ".error.code"),
        (
            json!({"error":{"code":"invalid_json","stage":"load"}}),
            ".error.stage",
        ),
        (json!({"matched":["test",{}]}), ".matched[1]"),
        (
            json!({"commands":[["write",{}, "set", {}]]}),
            ".commands[0]",
        ),
        (
            json!({"events":[{"ruleId":"x","name":"hello","payload":null}]}),
            ".events[0].payload",
        ),
        (
            json!({"updates":[{"factType":"f","id":"x","value":null,"path":"a","unused":0}]}),
            ".updates[0]",
        ),
    ] {
        let suite = json!({"cases":[{"name":"bad","facts":[],"expect":expect}]});
        invalid(&suite.to_string(), message);
    }
}

#[test]
fn error_labels_must_be_strings() {
    for (key, label) in [
        ("stage", "compile"),
        ("code", "invalid_json"),
        ("phase", "compile"),
    ] {
        let mut error = json!({"stage":"compile", "code":"invalid_json"});
        error[key] = json!({(label):null});
        let suite = json!({"cases":[{"name":"bad","facts":[],"expect":{"error":error}}]});
        invalid(&suite.to_string(), &format!(".error.{key}"));
    }
}

#[test]
fn reject_bad_suites_and_duplicate_keys_before_compiling() {
    let case =
        json!({"name":"x","facts":[],"expect":{"error":{"stage":"compile","code":"invalid_json"}}});
    invalid("[]", "expected an object");
    invalid(r#"{"cases":[]}"#, "at least one case");
    invalid(&json!({"cases":[case,case]}).to_string(), "cases[1].name");
    invalid(
        r#"{"cases":[{"name":" ","facts":[],"expect":{"events":[]}}]}"#,
        "cases[0].name",
    );
    invalid(
        r#"{"cases":[{"name":"x","facts":[],"expect":{"events":[],"ev\u0065nts":[]}}]}"#,
        "cases[0].expect.events",
    );
    let mut with_fact = case;
    with_fact["facts"] = json!([{"type":"order","id":"A","data":{}}]);
    invalid(
        &json!({"cases":[with_fact]}).to_string(),
        "compile cases require",
    );
    with_fact["facts"] = json!([["order", "A", {}]]);
    invalid(
        &json!({"cases":[with_fact]}).to_string(),
        "cases[0].facts[0]",
    );
}

#[test]
fn setup_failures_never_count_as_expected_engine_errors() {
    let stub = json!({"name":"host.test","arity":0,"value":true});
    for stubs in [
        json!([stub, stub]),
        json!([{"name":"string.upper","arity":1,"value":true}]),
        json!([{"name":"bad name","arity":0,"value":true}]),
        json!([{"name":"host.test","arity":0,"value":true,"error":"wrong"}]),
        json!([{"name":"host.test","arity":0}]),
    ] {
        let suite = json!({"stubs":stubs,"cases":[
            {"name":"bad","facts":[],"expect":{"error":{"stage":"compile","code":"invalid_json"}}}
        ]});
        invalid(&suite.to_string(), "$.stubs[");
    }
}

#[test]
fn usage_and_files_have_distinct_exit_status() {
    let cli = || Command::new(env!("CARGO_BIN_EXE_halo-cases"));
    assert!(cli().arg("--help").output().unwrap().status.success());
    assert_eq!(cli().output().unwrap().status.code(), Some(2));
    assert_eq!(
        cli()
            .args(["absent.json", "cases.json"])
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    );
    let output = invoke(&" ".repeat(4 * 1024 * 1024 + 1), CASES);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("exceeds"));
}
