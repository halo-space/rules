use super::*;

#[test]
fn assertions_are_validated_but_do_not_change_the_evidence() {
    let mut suite = orders();
    let data = coverage(RULES, &suite, 1);
    let row = &data["rules"][0];
    assert_eq!(row["executed"], 2);
    assert_eq!(row["hits"], 3);
    assert_eq!(row["selected"], 3);
    assert_eq!(row["patterns"][0]["failed"], 1);
    assert_eq!(row["patterns"][0]["interrupted"], 1);
    assert_eq!(data["errors"][0]["name"], "wrong amount type");
    assert_eq!(data["errors"][0]["error"]["path"], "rules[0].when[0].where");
    suite["cases"][0]["expect"] = json!({"events":[]});
    assert_eq!(coverage(RULES, &suite, 1), data);
    for case in suite["cases"].as_array_mut().unwrap() {
        case.as_object_mut().unwrap().remove("expect");
    }
    assert_eq!(coverage(RULES, &suite, 1), data);
}

#[test]
fn admission_and_interrupted_matches_do_not_supply_misses_or_selections() {
    let rules = json!([
        {"id":"early","when":[{"type":"order","as":"o"}],"then":[]},
        {"id":"off","enabled":false,"when":[{"type":"order","as":"o"}],"then":[]},
        {"id":"broken","when":[{"type":"order","as":"o"},{"type":"order","as":"p","where":"1 / 0 > 0"}],"then":[]},
        {"id":"later","when":[{"type":"order","as":"o"}],"then":[]}
    ]);
    let fact = json!({"type":"order","id":"x","data":{}});
    let suite = json!({"cases":[
        {"name":"bad input","facts":[fact,fact]},
        {"name":"broken query","facts":[fact]}
    ]});
    let data = coverage(&plan(&rules, "all"), &suite, 2);
    assert_eq!(data["summary"]["unreached"], 3);
    assert_eq!(data["summary"]["disabled"], 1);
    let rows = &data["rules"];
    assert_eq!(rows[0]["patterns"][0]["failed"], 1);
    assert_eq!(rows[0]["patterns"][0]["interrupted"], 0);
    assert_eq!(rows[0]["tested"], 0);
    assert_eq!(rows[0]["hits"], 0);
    assert_eq!(rows[2]["patterns"][0]["failed"], 1);
    assert_eq!(rows[2]["patterns"][1]["interrupted"], 1);
    assert_eq!(rows[3]["patterns"][0]["failed"], 0);
    assert_eq!(data["errors"][0]["error"]["code"], "duplicate_fact_id");
    assert_eq!(data["errors"][1]["error"]["path"], "rules[2].when[1].where");
}

#[test]
fn a_policy_conflict_is_distinct_from_policy_filtering() {
    let rules = json!([{"id":"once","when":[{"type":"order","as":"o"}],"then":[]}]);
    let data = coverage(&plan(&rules, "unique"), &inputs(), 1);
    let row = &data["rules"][0];
    assert_eq!(row["tested"], 1);
    assert_eq!(row["matched"], 1);
    assert_eq!(row["hits"], 1);
    assert_eq!(row["selected"], 1);
    assert_eq!(row["patterns"][0]["failed"], 1);
    assert_eq!(row["patterns"][0]["interrupted"], 0);
    assert_eq!(data["errors"][0]["error"]["code"], "policy_conflict");
}

#[test]
fn failed_actions_cannot_inflate_coverage_or_expose_a_partial_decision() {
    let rules = json!([{"id":"broken","when":[{"type":"order","as":"o"}],"then":[
        {"type":"event","event":"private-event"},
        {"type":"assign","target":"o.x","value":"1 / 0"}
    ]}]);
    let data = coverage(&plan(&rules, "all"), &inputs(), 2);
    let row = &data["rules"][0];
    assert_eq!(row["status"], "unreached");
    assert_eq!(row["hits"], 0);
    assert_eq!(row["selected"], 0);
    assert_eq!(row["patterns"][0]["failed"], 2);
    assert_eq!(row["patterns"][0]["interrupted"], 0);
    assert_eq!(data["errors"][1]["error"]["phase"], "action");
    assert!(!data.to_string().contains("private-event"));
}

#[test]
fn error_previews_are_bounded_but_all_samples_are_counted() {
    let mut suite = orders();
    let bad = suite["cases"][2].clone();
    let mut cases = Vec::new();
    for i in 0..34 {
        let mut case = bad.clone();
        case["name"] = json!(format!("invalid {i}"));
        cases.push(case);
    }
    cases.push(suite["cases"][0].clone());
    suite["cases"] = Value::Array(cases);
    let data = coverage(RULES, &suite, 34);
    assert_eq!(data["errors"][31]["name"], "invalid 31");
    assert_eq!(data["omitted"], 2);
    assert_eq!(data["rules"][0]["executed"], 1);
    assert_eq!(data["rules"][0]["patterns"][0]["interrupted"], 34);
}

#[test]
fn invalid_cases_or_compilation_return_no_coverage_report() {
    for (rules, suite) in [
        ("{", CASES),
        (RULES, r#"{"cases":[]}"#),
        (
            RULES,
            r#"{"cases":[{"name":"a","facts":[],"expect":{"bad":[]}}]}"#,
        ),
        (RULES, r#"{"cases":[{"name":"a","facts":[],"facts":[]}]}"#),
        (RULES, r#"{"cases":[{"name":"a","facts":[]}]}"#),
    ] {
        let out = launch(rules, Mode::Coverage, suite);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(out.stdout.is_empty(), "unexpected report {out:?}");
        assert!(!out.stderr.is_empty(), "missing diagnostic {out:?}");
    }
}
