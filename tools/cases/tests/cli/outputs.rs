use super::*;

#[test]
fn all_channels_report_the_first_difference_and_continue() {
    let mut suite = orders();
    let base = &suite["cases"][0];
    let mut cases = Vec::new();
    let changes = [
        (
            "matched[0].bindings.o.id",
            "/matched/0/bindings/o/id",
            json!("B"),
        ),
        ("updates[0].value", "/updates/0/value", json!("approved")),
        (
            "events[0].payload.status",
            "/events/0/payload/status",
            json!("done"),
        ),
        (
            "commands[0].args.items[0].amount",
            "/commands/0/args/items/0/amount",
            json!(999),
        ),
        (
            "commands[0].bindings.o.type",
            "/commands/0/bindings/o/type",
            json!("item"),
        ),
    ];
    for (name, pointer, new) in &changes {
        let mut case = base.clone();
        case["name"] = json!(name);
        *case["expect"].pointer_mut(pointer).unwrap() = new.clone();
        cases.push(case);
    }
    let mut early = base.clone();
    early["name"] = json!("first only");
    early["expect"] = json!({"commands":[], "events":[], "updates":[], "matched":[]});
    cases.push(early);
    cases.push(base.clone());
    suite["cases"] = Value::Array(cases);
    let result = report(RULES, &suite, changes.len() + 1);
    for (i, (name, _, _)) in changes.iter().enumerate() {
        let diff = &result["cases"][i]["diff"];
        assert_eq!(diff["path"], *name);
        assert_eq!(diff["ruleId"], "review");
    }
    let diff = &result["cases"][changes.len()]["diff"];
    assert_eq!(diff["path"], "matched[0]");
    assert_eq!(diff["expected"], "<missing>");
    assert_eq!(result["cases"][changes.len() + 1]["passed"], true);
}

#[test]
fn updates_follow_selected_rule_order_and_repeated_assignments() {
    let source = json!({"schemaVersion":"1.0","id":"test","rules":[
        {"id":"second","when":[{"type":"order","as":"o"}],"then":[
            {"type":"assign","target":"o.c","value":"o.b + 1"}
        ]},
        {"id":"first","rank":5,"when":[{"type":"order","as":"o"}],"then":[
            {"type":"assign","target":"o.a","value":"1"},
            {"type":"event","event":"marked"},
            {"type":"assign","target":"o.b","value":"o.a + 1"}
        ]}
    ]});
    let facts = json!([{"type":"order","id":"x","data":{}}]);
    let updates = [("a", 1), ("b", 2), ("c", 4)].map(
        |(key, value)| json!({"factType":"order","id":"x","path":format!("o.{key}"),"value":value}),
    );
    let suite = json!({"cases":[
        {"name":"owner","facts":facts,"expect":{"matched":["first","second"],"updates":updates}},
        {"name":"order","facts":facts,"expect":{"matched":["second","first"]}},
        {"name":"explicit empty","facts":facts,"expect":{"events":[]}},
        {"name":"missing","facts":facts,"expect":{"matched":["first","second","third"]}}
    ]});
    let result = report(&source.to_string(), &suite, 4);
    let diff = &result["cases"][0]["diff"];
    assert_eq!(diff["path"], "updates[2].value");
    assert_eq!(diff["ruleId"], "second");
    assert_eq!(diff["expected"], "4");
    assert_eq!(diff["actual"], "3");
    assert_eq!(result["cases"][1]["diff"]["path"], "matched[0]");
    assert_eq!(result["cases"][2]["diff"]["path"], "events[0]");
    assert_eq!(result["cases"][3]["diff"]["ruleId"], "third");
    assert_eq!(result["cases"][3]["diff"]["actual"], "<missing>");
    let mut first = source;
    first["policy"] = json!("first");
    let suite = json!({"cases":[{"name":"selected","facts":facts,"expect":{"matched":["first"]}}]});
    report(&first.to_string(), &suite, 0);
}

#[test]
fn json_values_keep_precision_and_distinguish_missing_from_null() {
    let source = json!({"schemaVersion":"1.0","id":"test","rules":[
        {"id":"send","when":[{"type":"order","as":"o"}],"then":[
            {"type":"event","event":"new","payload":{"item":"{{o.data}}"}}
        ]}
    ]});
    let data = json!({"k.a":[{"n":9_007_199_254_740_993_u64,"$serde_json::private::Number":"123","q\"":null}]});
    let case = |name: &str, expected: &Value| {
        json!({
            "name":name, "facts":[{"type":"order","id":"x","data":data}],
            "expect":{"events":[{"name":"new","ruleId":"send","payload":{"item":expected}}]}
        })
    };
    let mut missing = data.clone();
    missing["k.a"][0].as_object_mut().unwrap().remove("q\"");
    let mut rounded = data.clone();
    rounded["k.a"][0]["n"] = json!(9_007_199_254_740_992_u64);
    let suite =
        json!({"cases":[case("same",&data),case("missing",&missing),case("rounded",&rounded)]});
    let result = report(&source.to_string(), &suite, 2);
    let diff = &result["cases"][1]["diff"];
    assert_eq!(diff["path"], r#"events[0].payload.item["k.a"][0]["q\""]"#);
    assert_eq!(diff["expected"], "<missing>");
    assert_eq!(diff["actual"], "null");
    assert_eq!(result["cases"][2]["diff"]["actual"], "9007199254740993");
}

#[test]
fn previews_stop_at_a_character_boundary() {
    let mut suite = orders();
    suite["cases"][0]["expect"]["updates"][0]["value"] = json!("界".repeat(1000));
    let report = report(RULES, &suite, 1);
    let preview = report["cases"][0]["diff"]["expected"].as_str().unwrap();
    assert!(preview.ends_with("..."));
    assert!(preview.len() <= 160);
}
