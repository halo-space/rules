//! Keep inputs as text so the test itself cannot round an integer before the CLI sees it.
use super::{Mode, Value, launch};

const LOW: &str = "18446744073709551616";
const HIGH: &str = "18446744073709551617";

const RULE: &str = r#"{
    "schemaVersion":"1.0","id":"orders","rules":[{
        "id":"pay","when":[{"type":"order","as":"o"}],
        "then":[{"type":"event","event":"paid","payload":{"ids":[18446744073709551616]}}]
    }]
}"#;
const CASE: &str = r#"{"cases":[{
    "name":"payment","facts":[{"type":"order","id":"A","data":{}}],
    "expect":{"events":[{"ruleId":"pay","name":"paid","payload":{"ids":[18446744073709551616]}}]}
}]}"#;

fn run(source: &str, mode: Mode<'_>, suite: &str, code: i32) -> Value {
    let out = launch(source, mode, suite);
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    serde_json::from_slice(&out.stdout).expect("JSON report")
}

#[test]
fn expectations_distinguish_adjacent_integers_outside_native_ranges() {
    for (actual, expected) in [
        (LOW, HIGH),
        ("-9223372036854775809", "-9223372036854775810"),
        (
            "340282366920938463463374607431768211456",
            "340282366920938463463374607431768211457",
        ),
    ] {
        let rule = RULE.replace(LOW, actual);
        let same = run(&rule, Mode::Check, &CASE.replace(LOW, actual), 0);
        assert_eq!(same["passed"], 1);
        let report = run(&rule, Mode::Check, &CASE.replace(LOW, expected), 1);
        let diff = &report["cases"][0]["diff"];
        assert_eq!(diff["path"], "events[0].payload.ids[0]");
        assert_eq!(diff["ruleId"], "pay");
        assert_eq!(diff["expected"], expected);
        assert_eq!(diff["actual"], actual);
    }
}

#[test]
fn replay_keeps_exact_action_values_and_business_keys() {
    let marker = r#"{"$serde_json::private::Number":"18446744073709551616"}"#;
    for next in [HIGH, marker, r#""18446744073709551616""#] {
        let new = RULE.replace(LOW, next);
        let same = run(&new, Mode::Compare(&new), CASE, 0);
        assert_eq!(same["unchanged"], 1);
        let report = run(RULE, Mode::Compare(&new), CASE, 1);
        assert_eq!(report["changed"], 1);
        let diff = &report["cases"][0]["diffs"][0];
        assert_eq!(diff["path"], "actions[0].payload.ids[0]");
        assert_eq!(diff["before"], LOW);
        assert_eq!(diff["after"], next);
    }
}

#[test]
fn assigned_integers_reach_updates_and_final_facts() {
    let source = r#"{"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"set","when":[{"type":"order","as":"o"}],
        "then":[{"type":"assign","target":"o.payment","value":"o.old"}]
    }]}"#;
    let cases = r#"{"cases":[{"name":"replace","facts":[{"type":"order","id":"A",
        "data":{"old":18446744073709551616,"new":18446744073709551617}}]}]}"#;
    let next = source.replace("o.old", "o.new");
    let report = run(source, Mode::Compare(&next), cases, 1);
    let diffs = report["cases"][0]["diffs"].as_array().unwrap();
    assert_eq!(diffs.len(), 2);
    assert_eq!(diffs[0]["path"], "actions[0].value");
    assert_eq!(diffs[1]["path"], "facts[0].data.payment");
    for diff in diffs {
        assert_eq!(diff["before"], LOW);
        assert_eq!(diff["after"], HIGH);
    }
}

#[test]
fn output_comparison_preserves_decimal_scale() {
    let source = RULE.replace(LOW, "1.00");
    let report = run(&source, Mode::Check, &CASE.replace(LOW, "1.0"), 1);
    let diff = &report["cases"][0]["diff"];
    assert_eq!(diff["expected"], "1.0");
    assert_eq!(diff["actual"], "1.00");
}

#[test]
fn facts_and_fixed_responses_select_the_same_cases_in_coverage() {
    let source = r#"{"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"review","when":[{"type":"order","as":"o","where":"o.amount > host.limit()"}],
        "then":[]
    }]}"#;
    let cases = r#"{
        "stubs":[{"name":"host.limit","arity":0,"value":18446744073709551617}],
        "cases":[
            {"name":"equal","facts":[{"type":"order","id":"A","data":{"amount":18446744073709551617}}],
             "expect":{"matched":[]}},
            {"name":"above","facts":[{"type":"order","id":"B","data":{"amount":18446744073709551618}}],
             "expect":{"matched":["review"]}}
        ]
    }"#;
    let coverage = run(source, Mode::Coverage, cases, 0);
    let row = &coverage["rules"][0];
    assert_eq!(row["status"], "executed");
    assert_eq!(row["tested"], 2);
    assert_eq!(row["executed"], 1);
    assert_eq!(row["hits"], 1);
    let report = run(source, Mode::Check, cases, 0);
    assert_eq!(report["passed"], 2);
}
