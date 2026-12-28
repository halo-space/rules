use super::*;

#[test]
fn compile_and_run_errors_cannot_satisfy_one_another() {
    let mut suite = json!({
        "stubs":[{"name":"host.threshold","arity":0,"error":"offline"}],
        "cases":[
            {"name":"compile","facts":[],"expect":{"error":{"stage":"compile","code":"expression_evaluation","phase":"compile","path":"payloads[0].expression"}}},
            {"name":"run","facts":[],"expect":{"error":{"code":"expression_evaluation"}}},
            {"name":"unexpected","facts":[],"expect":{"matched":[]}}
        ]
    });
    let report_a = report(RULES, &suite, 2);
    assert_eq!(report_a["cases"][1]["diff"]["path"], "error.stage");
    assert_eq!(report_a["cases"][2]["diff"]["path"], "error");
    assert!(
        report_a["cases"][2]["diff"]["actual"]
            .as_str()
            .unwrap()
            .contains("payloads[0].expression")
    );
    suite["stubs"] = orders()["stubs"].take();
    let report_b = report(RULES, &suite, 2);
    for i in 0..2 {
        assert_eq!(report_b["cases"][i]["diff"]["actual"], r#""success""#);
    }
}

#[test]
fn each_error_constraint_matters() {
    let mut suite = orders();
    let base = &suite["cases"][2];
    let changes = [
        ("code", "policy_conflict"),
        ("phase", "action"),
        ("ruleId", "other"),
        ("path", "somewhere"),
    ];
    let mut cases = Vec::new();
    for (key, value) in changes {
        let mut case = base.clone();
        case["name"] = json!(key);
        case["expect"]["error"][key] = json!(value);
        cases.push(case);
    }
    cases.push(base.clone());
    suite["cases"] = Value::Array(cases);
    let result = report(RULES, &suite, changes.len());
    for (i, (key, _)) in changes.iter().enumerate() {
        let diff = &result["cases"][i]["diff"];
        assert_eq!(diff["path"], format!("error.{key}"));
        assert_eq!(diff["ruleId"], "review");
    }
}

#[test]
fn fact_and_action_errors_keep_original_locations() {
    let rules = json!({"schemaVersion":"1.0","id":"test","rules":[
        {"id":"write","when":[{"type":"order","as":"o"}],
         "then":[{"type":"assign","target":"o.total","value":"host.rate(o.amount)"}]}
    ]});
    let order = json!({"type":"order","id":"a","data":{"amount":10}});
    let suite = json!({"stubs":[{"name":"host.rate","arity":1,"error":"not available"}],"cases":[
        {"name":"duplicate","facts":[order,order],"expect":{"error":{"code":"duplicate_fact_id","phase":"fact","path":"facts[1].id"}}},
        {"name":"action","facts":[order],"expect":{"error":{"code":"expression_evaluation","phase":"action","ruleId":"write","path":"rules[0].then[0]"}}},
        {"name":"recovery","facts":[],"expect":{"matched":[]}}
    ]});
    report(&rules.to_string(), &suite, 0);
}

#[test]
fn malformed_rule_text_is_an_engine_compile_failure() {
    let suite = json!({"cases":[
        {"name":"invalid","facts":[],"expect":{"error":{"stage":"compile","code":"invalid_json"}}}
    ]});
    report("{", &suite, 0);
}
