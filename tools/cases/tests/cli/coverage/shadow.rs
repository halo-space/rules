use super::*;

fn rule(id: &str, rank: i32, test: &str) -> Value {
    json!({"id":id,"rank":rank,"when":[{"type":"order","as":"o","where":test}],"then":[]})
}

#[test]
fn only_competing_rules_explain_observed_losses() {
    let mut suite = inputs();
    let report = coverage(ROUTING, &suite, 0);
    assert_eq!(report["policy"], "first");
    assert_eq!(report["rules"][4]["rank"], 10);
    assert_eq!(
        report["rules"][3]["shadow"],
        json!({
            "kind":"full","cases":1,"hits":2,"higher":1,"earlier":0,
            "example":{"case":"two large orders","truncated":false,"by":[4],"omitted":0,"rank":10}
        })
    );
    for i in [0, 1, 2, 4] {
        assert!(report["rules"][i].get("shadow").is_none());
    }
    suite["cases"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"approved","facts":[
            {"type":"order","id":"a","data":{"amount":5000}},
            {"type":"approval","id":"x","data":{"orderId":"a"}}
        ]}));
    let report = coverage(ROUTING, &suite, 0);
    let review = &report["rules"][4];
    assert_eq!(review["status"], "executed");
    assert_eq!(review["shadow"]["kind"], "partial");
    assert_eq!(review["shadow"]["hits"], 1);
    assert_eq!(review["shadow"]["example"]["by"], json!([2]));
    assert_eq!(report["rules"][3]["shadow"]["cases"], 2);
    assert_eq!(report["rules"][3]["shadow"]["example"]["case"], "approved");
    suite["cases"].as_array_mut().unwrap().reverse();
    assert_eq!(coverage(ROUTING, &suite, 0), report);
}

#[test]
fn first_breaks_ties_by_declaration_and_priority_keeps_the_group() {
    let rules = json!([
        rule("high", 1, "o.amount < 100"),
        rule("early", -2, "true"),
        rule("later", -2, "true")
    ]);
    let suite = inputs();
    let first = coverage(&plan(&rules, "first"), &suite, 0);
    let shadow = &first["rules"][2]["shadow"];
    assert_eq!(shadow["earlier"], 1);
    assert_eq!(shadow["higher"], 1);
    assert_eq!(shadow["cases"], 2);
    assert_eq!(shadow["hits"], 3);
    let priority = coverage(&plan(&rules, "priority"), &suite, 0);
    let shadow = &priority["rules"][2]["shadow"];
    assert_eq!(shadow["kind"], "partial");
    assert_eq!(shadow["earlier"], 0);
    assert_eq!(shadow["higher"], 1);
    assert_eq!(shadow["hits"], 1);
    let mut tied = inputs();
    tied["cases"].as_array_mut().unwrap().truncate(1);
    let row = &coverage(&plan(&rules, "first"), &tied, 0)["rules"][2];
    assert_eq!(row["shadow"]["earlier"], 1);
    assert_eq!(row["shadow"]["example"]["by"], json!([1]));
}

#[test]
fn priority_evidence_is_bounded_and_stable_on_a_shared_utf8_prefix() {
    let mut rules = vec![rule("low", 0, "true")];
    rules.extend((0..10).map(|i| rule(&format!("win{i}"), 1, "true")));
    let source = plan(&Value::Array(rules), "priority");
    let mut suite = inputs();
    let prefix = format!("a{}", "界".repeat(42));
    suite["cases"][0]["name"] = json!(format!("{prefix}b"));
    suite["cases"][1]["name"] = json!(format!("{prefix}a"));
    let report = coverage(&source, &suite, 0);
    let example = &report["rules"][0]["shadow"]["example"];
    assert_eq!(example["case"], format!("a{}", "界".repeat(39)));
    assert_eq!(example["truncated"], true);
    assert_eq!(example["by"], json!([1, 2, 3, 4, 5, 6, 7, 8]));
    assert_eq!(example["omitted"], 2);
    suite["cases"].as_array_mut().unwrap().reverse();
    assert_eq!(coverage(&source, &suite, 0), report);
}

#[test]
fn no_shadow_for_all_unique_or_failed_actions() {
    let mut rules = json!([rule("high", 2, "true"), rule("low", 0, "true")]);
    for (policy, failed) in [("all", 0), ("unique", 2)] {
        let report = coverage(&plan(&rules, policy), &inputs(), failed);
        for row in report["rules"].as_array().unwrap() {
            assert!(row.get("shadow").is_none());
        }
    }
    rules[0]["then"] = json!([{"type":"assign","target":"o.x","value":"1 / 0"}]);
    for policy in ["first", "priority"] {
        let report = coverage(&plan(&rules, policy), &inputs(), 2);
        assert!(report["rules"][1].get("shadow").is_none());
    }
}
