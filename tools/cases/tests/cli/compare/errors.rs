use super::*;

#[test]
fn policy_failure_retains_raw_hits_without_a_synthetic_selection() {
    let rows = [rule("many", "true")];
    let all = source(&rows, "all");
    let unique = source(&rows, "unique");
    let cases = replay(&all, &unique, &inputs(), 1);
    let row = &cases[0];
    assert_eq!(paths(row), ["error"]);
    assert_eq!(row["diffs"][0]["kind"], "added");
    assert_eq!(row["after"]["error"]["code"], "policy_conflict");
    assert_eq!(row["after"]["hits"], 2);
    assert!(row["after"]["selected"].is_null());
    assert!(row["after"]["actions"].is_null());
    let cases = replay(&unique, &all, &inputs(), 1);
    assert_eq!(cases[0]["diffs"][0]["kind"], "removed");
    replay(&unique, &unique, &inputs(), 0);
}

#[test]
fn different_error_stages_and_paths_survive_a_shared_code() {
    let mut r = rule("math", "1 / 0 > 1");
    let run = source(&[r.clone()], "first");
    let mut bad: Value = serde_json::from_str(&run).unwrap();
    bad["payloads"] = json!([{"name":"bad","expression":"1 / 0"}]);
    let cases = replay(&bad.to_string(), &run, &inputs(), 1);
    assert_eq!(cases[0]["before"]["error"]["stage"], "compile");
    assert_eq!(cases[0]["after"]["error"]["stage"], "run");
    assert_eq!(cases[0]["after"]["error"]["ruleId"], "math");
    let changes = paths(&cases[0]);
    assert!(changes.contains(&"error.stage"));
    assert!(changes.contains(&"error.location.path"));
    assert!(!changes.contains(&"error.code"));
    r["when"][0]["where"] = json!("true");
    r["then"] = json!([{"type":"assign","target":"o.x","value":"1 / 0"}]);
    let cases = replay(&run, &source(&[r], "first"), &inputs(), 1);
    assert!(paths(&cases[0]).contains(&"error.location.phase"));
    assert_eq!(cases[0]["after"]["error"]["path"], "rules[0].then[0]");
}

#[test]
fn only_completed_actions_are_compared_on_failed_runs() {
    let mut r = rule("math", "true");
    r["then"] = json!([
        {"type":"event","event":"before"},
        {"type":"assign","target":"o.x","value":"1 / 0"},
        {"type":"event","event":"never"}
    ]);
    let old = source(&[r.clone()], "all");
    r["then"][2]["event"] = json!("not reached");
    replay(&old, &source(&[r.clone()], "all"), &inputs(), 0);
    r["then"][0]["event"] = json!("changed");
    let cases = replay(&old, &source(&[r], "all"), &inputs(), 1);
    assert_eq!(cases[0]["after"]["actions"], 1);
    assert_eq!(paths(&cases[0]), ["actions[0]", "actions[0]"]);
    assert!(diffs(&cases[0]).iter().all(|d| d["ruleId"] == "math"));
}

#[test]
fn compiler_errors_are_reported_per_case_and_execution_continues() {
    let rows = replay("{", RULES, &orders(), 4);
    assert_eq!(rows[0]["before"]["error"]["code"], "invalid_json");
    assert_eq!(rows[2]["after"]["error"]["phase"], "match");
    assert_eq!(rows[3]["after"]["hits"], 2);
    assert_eq!(paths(&rows[3]), ["error"]);
}

#[test]
fn resource_names_are_distinct_from_source_paths() {
    let old = source(&[rule("small", "true")], "all");
    let new = source(&[rule("large", &"1".repeat(16_385))], "all");
    let cases = replay(&old, &new, &inputs(), 1);
    let error = &cases[0]["after"]["error"];
    assert_eq!(error["phase"], "limit", "{error}");
    assert!(error["resource"].is_string());
    assert_ne!(error["resource"], error["path"]);
}
