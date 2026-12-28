use super::*;

mod bindings;
mod errors;
mod results;

const CANDIDATE: &str = include_str!("../../orders/candidate.json");

fn replay(old: &str, new: &str, suite: &Value, changed: usize) -> Value {
    let output = launch(old, Mode::Compare(new), &suite.to_string());
    assert_eq!(
        output.status.code(),
        Some(i32::from(changed != 0)),
        "{output:?}"
    );
    assert!(output.stderr.is_empty(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).expect("comparison JSON");
    let cases = suite["cases"].as_array().unwrap();
    assert_eq!(report["changed"], changed, "{report}");
    assert_eq!(report["unchanged"], cases.len() - changed);
    assert_eq!(report["cases"].as_array().unwrap().len(), cases.len());
    for (index, case) in cases.iter().enumerate() {
        assert_eq!(report["cases"][index]["name"], case["name"]);
    }
    report["cases"].clone()
}

fn diffs(case: &Value) -> &[Value] {
    case["diffs"].as_array().unwrap()
}

fn paths(case: &Value) -> Vec<&str> {
    diffs(case)
        .iter()
        .map(|row| row["path"].as_str().unwrap())
        .collect()
}

fn inputs() -> Value {
    json!({"cases":[{"name":"orders", "facts":[
        {"type":"order","id":"A","data":{"amount":1000}},
        {"type":"order","id":"B","data":{"amount":2000}}
    ]}]})
}

fn rule(id: &str, condition: &str) -> Value {
    json!({"id":id,"when":[{"type":"order","as":"o","where":condition}],"then":[]})
}

fn source(rules: &[Value], policy: &str) -> String {
    json!({"schemaVersion":"1.0","id":"orders","policy":policy,"rules":rules}).to_string()
}

#[test]
fn supplied_suite_separates_threshold_and_effect_order_changes() {
    let cases = replay(RULES, CANDIDATE, &orders(), 2);
    assert_eq!(cases[0]["before"]["hits"], 1);
    assert_eq!(cases[0]["after"]["hits"], 0);
    assert_eq!(
        paths(&cases[0]),
        [
            "hits[0]",
            "selected[0]",
            "actions[0]",
            "actions[1]",
            "actions[2]",
            "facts[0].data.status"
        ]
    );
    assert!(diffs(&cases[0]).iter().all(|d| d["kind"] == "removed"));
    assert_eq!(cases[2]["after"]["error"]["code"], "expression_evaluation");
    assert_eq!(diffs(&cases[2]), &[] as &[Value]);
    assert_eq!(
        paths(&cases[3]),
        ["actions[2]", "actions[1]", "actions[5]", "actions[4]"]
    );
    assert!(
        diffs(&cases[3])
            .iter()
            .all(|d| d["kind"] == "changed" && d["ruleId"] == "review")
    );
    let reverse = replay(CANDIDATE, RULES, &orders(), 2);
    assert!(diffs(&reverse[0]).iter().all(|d| d["kind"] == "added"));
}

#[test]
fn metadata_and_assertion_verdicts_do_not_change_a_comparison() {
    let mut new: Value = serde_json::from_str(RULES).unwrap();
    new["version"] = json!("next");
    let mut suite = orders();
    suite["cases"][0]["expect"] = json!({"events":[]});
    replay(RULES, &new.to_string(), &suite, 0);
    let output = invoke(RULES, &suite.to_string());
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn setup_failures_remain_separate() {
    for suite in [
        r#"{"cases":[]}"#,
        r#"{"cases":[{"name":"bad","facts":[],"expect":{"mached":[]}}]}"#,
        r#"{"cases":[{"name":"bad","facts":[],"facts":[]}]}"#,
        r#"{"stubs":[{"name":"list.length","arity":1,"value":3}],"cases":[{"name":"x","facts":[]}]}"#,
    ] {
        let output = launch(RULES, Mode::Compare(RULES), suite);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty(), "{output:?}");
    }
    assert_eq!(invoke(RULES, &inputs().to_string()).status.code(), Some(2));
}
