use super::*;

mod errors;
mod shadow;

const ROUTING: &str = include_str!("../../orders/coverage.json");
const SAMPLES: &str = include_str!("../../orders/samples.json");

fn coverage(source: &str, suite: &Value, failed: usize) -> Value {
    let output = launch(source, Mode::Coverage, &suite.to_string());
    assert_eq!(
        output.status.code(),
        Some(i32::from(failed > 0)),
        "{output:?}"
    );
    assert!(output.stderr.is_empty(), "{output:?}");
    let data: Value = serde_json::from_slice(&output.stdout).expect("coverage report");
    let total = suite["cases"].as_array().unwrap().len();
    assert_eq!(
        data["cases"],
        json!({"total":total,"succeeded":total-failed,"failed":failed})
    );
    assert_eq!(data["errors"].as_array().unwrap().len(), failed.min(32));
    assert_eq!(data["omitted"], failed.saturating_sub(32));
    let rows = data["rules"].as_array().unwrap();
    let mut enabled = 0;
    for status in [
        "disabled",
        "unreached",
        "unmatched",
        "unselected",
        "executed",
    ] {
        let count = rows.iter().filter(|r| r["status"] == status).count();
        assert_eq!(data["summary"][status], count);
        if status != "disabled" {
            enabled += count;
        }
    }
    assert_eq!(data["summary"]["enabled"], enabled);
    assert_eq!(data["summary"]["disabled"], rows.len() - enabled);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row["index"], i);
    }
    data
}

fn plan(rules: &Value, policy: &str) -> String {
    json!({"schemaVersion":"1.0","id":"coverage","rules":rules,"policy":policy}).to_string()
}

fn inputs() -> Value {
    serde_json::from_str(SAMPLES).unwrap()
}

#[test]
fn strongest_status_preserves_source_order_and_excludes_disabled() {
    let mut suite = inputs();
    let data = coverage(ROUTING, &suite, 0);
    assert_eq!(
        data["summary"],
        json!({
            "enabled":4, "disabled":1, "unreached":1, "unmatched":1, "unselected":1, "executed":1
        })
    );
    let rows = &data["rules"];
    for (i, (id, status)) in [
        ("refund", "unreached"),
        ("legacy", "disabled"),
        ("escalate", "unmatched"),
        ("notify", "unselected"),
        ("review", "executed"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(rows[i]["id"], id);
        assert_eq!(rows[i]["status"], status);
    }
    assert_eq!(rows[0]["patterns"][0]["empty"], 3);
    assert_eq!(rows[0]["tested"], 0);
    assert_eq!(rows[1]["patterns"], json!([]));
    assert_eq!(rows[2]["patterns"][0]["reached"], 3);
    assert_eq!(rows[2]["patterns"][0]["passed"], 0);
    assert_eq!(rows[2]["patterns"][1]["reached"], 0);
    assert_eq!(rows[3]["hits"], 2);
    assert_eq!(rows[3]["selected"], 0);
    assert_eq!(rows[4]["tested"], 2);
    assert_eq!(rows[4]["matched"], 1);
    assert_eq!(rows[4]["executed"], 1);
    assert_eq!(rows[4]["hits"], 2);
    assert_eq!(rows[4]["selected"], 1);
    suite["cases"].as_array_mut().unwrap().reverse();
    assert_eq!(coverage(ROUTING, &suite, 0), data);
}

#[test]
fn more_samples_close_gaps_without_changing_the_definitions() {
    let mut suite = inputs();
    suite["cases"].as_array_mut().unwrap().extend([
        json!({"name":"refund","facts":[{"type":"refund","id":"r","data":{}}]}),
        json!({"name":"approved","facts":[
            {"type":"order","id":"a","data":{"amount":5000}},
            {"type":"approval","id":"x","data":{"orderId":"a"}}
        ]}),
    ]);
    let data = coverage(ROUTING, &suite, 0);
    assert_eq!(data["summary"]["executed"], 3);
    assert_eq!(data["summary"]["unselected"], 1);
    assert_eq!(data["rules"][2]["patterns"][1]["passed"], 1);
    assert_eq!(data["rules"][4]["status"], "executed");
    assert_eq!(data["rules"][4]["matched"], 2);
    assert_eq!(data["rules"][4]["executed"], 1);
}

#[test]
fn empty_and_disabled_plans_have_no_denominator() {
    let off = json!({"id":"off","enabled":false,"when":[{"type":"order","as":"o"}],"then":[]});
    for rules in [json!([]), json!([off])] {
        let data = coverage(&plan(&rules, "all"), &inputs(), 0);
        assert_eq!(data["summary"]["enabled"], 0);
        assert_eq!(data["summary"]["disabled"], rules.as_array().unwrap().len());
        assert_eq!(data["summary"]["unreached"], 0);
    }
}

#[test]
fn absence_can_exercise_not_but_cannot_supply_an_exists_witness() {
    let rules = json!([
        {"id":"negative","when":[{"type":"missing","as":"m","mode":"not"}],"then":[]},
        {"id":"positive","when":[{"type":"missing","as":"m","mode":"exists"}],"then":[]},
        {"id":"blocked","when":[{"type":"order","as":"o","mode":"not"}],"then":[]},
        {"id":"join","when":[{"type":"order","as":"o"},{"type":"missing","as":"m","mode":"exists"}],"then":[]}
    ]);
    let mut suite = inputs();
    suite["cases"].as_array_mut().unwrap().truncate(2);
    let data = coverage(&plan(&rules, "all"), &suite, 0);
    let rows = &data["rules"];
    assert_eq!(rows[0]["status"], "executed");
    assert_eq!(rows[0]["patterns"][0]["empty"], 2);
    assert_eq!(rows[0]["patterns"][0]["passed"], 2);
    assert_eq!(rows[1]["status"], "unreached");
    assert_eq!(rows[1]["patterns"][0]["empty"], 2);
    assert_eq!(rows[2]["status"], "unmatched");
    assert_eq!(rows[3]["status"], "unmatched");
    assert_eq!(rows[3]["patterns"][1]["empty"], 2);
}

#[test]
fn selections_count_bindings_even_with_zero_actions_and_no_assertions() {
    let rules = json!([
        {"id":"low","when":[{"type":"order","as":"o"}],"then":[]},
        {"id":"high","rank":1,"when":[{"type":"order","as":"o"}],"then":[]}
    ]);
    for (policy, low, high) in [("all", 3, 3), ("priority", 0, 3), ("first", 0, 2)] {
        let data = coverage(&plan(&rules, policy), &inputs(), 0);
        let rows = &data["rules"];
        assert_eq!(rows[0]["selected"], low);
        assert_eq!(rows[1]["selected"], high);
        assert_eq!(rows[1]["hits"], 3);
        assert_eq!(rows[1]["matched"], 2);
        assert_eq!(rows[1]["executed"], 2);
    }
}
