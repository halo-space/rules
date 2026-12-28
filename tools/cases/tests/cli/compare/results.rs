use super::*;

#[test]
fn same_hit_count_with_different_filtered_bindings_is_visible() {
    let winner = rule("winner", "o.amount == 1000");
    let old = source(
        &[winner.clone(), rule("other", "o.amount == 1000")],
        "first",
    );
    let new = source(&[winner, rule("other", "o.amount == 2000")], "first");
    let cases = replay(&old, &new, &inputs(), 1);
    let row = &cases[0];
    assert_eq!(row["before"], row["after"]);
    assert_eq!(paths(row), ["hits[1]", "hits[1]"]);
    let diff = diffs(row);
    assert_eq!(diff[0]["kind"], "removed");
    assert_eq!(diff[1]["kind"], "added");
    let bound = |s: &Value| {
        serde_json::from_str::<Value>(s.as_str().unwrap()).unwrap()["bindings"]["o"].clone()
    };
    assert_eq!(bound(&diff[0]["before"]), 0);
    assert_eq!(bound(&diff[1]["after"]), 1);
}

#[test]
fn policy_changes_only_selection_and_rank_changes_order() {
    let mut rules = [rule("a", "o.amount == 1000"), rule("b", "o.amount == 2000")];
    let all = source(&rules, "all");
    let first = source(&rules, "first");
    let rows = replay(&all, &first, &inputs(), 1);
    assert_eq!(paths(&rows[0]), ["selected[1]"]);
    rules[1]["rank"] = json!(4);
    let rows = replay(&all, &source(&rules, "all"), &inputs(), 1);
    assert_eq!(paths(&rows[0]), ["selected[1]", "selected[0]"]);
    assert!(diffs(&rows[0]).iter().all(|d| d["kind"] == "changed"));
    rules.swap(0, 1);
    replay(
        &source(&rules, "all"),
        &{
            rules.swap(0, 1);
            source(&rules, "all")
        },
        &inputs(),
        0,
    );
}

#[test]
fn inserting_a_hit_does_not_reassign_another_orders_actions() {
    let mut old: Value = serde_json::from_str(RULES).unwrap();
    old["rules"][0]["when"][0]["where"] = json!("o.amount > threshold");
    let mut suite = inputs();
    suite["stubs"] = orders()["stubs"].take();
    let rows = replay(&old.to_string(), RULES, &suite, 1);
    assert_eq!(
        paths(&rows[0]),
        [
            "hits[0]",
            "selected[0]",
            "actions[0]",
            "actions[1]",
            "actions[2]",
            "facts[0].data.status"
        ]
    );
    assert!(diffs(&rows[0]).iter().all(|d| d["kind"] == "added"));
}

#[test]
fn compare_all_rendered_channels_and_final_fact_fields() {
    let mut next: Value = serde_json::from_str(RULES).unwrap();
    next["rules"][0]["then"][0]["value"] = json!("'hold'");
    next["rules"][0]["then"][2]["args"]["items"][0]["amount"] = json!("{{o.amount + 1}}");
    let rows = replay(RULES, &next.to_string(), &orders(), 2);
    assert_eq!(
        paths(&rows[0]),
        [
            "actions[0].value",
            "actions[1].payload.status",
            "actions[2].args.items[0].amount",
            "facts[0].data.status"
        ]
    );
    assert_eq!(rows[0]["diffs"][2]["before"], "1000");
    assert_eq!(rows[0]["diffs"][2]["after"], "1001");
    assert_eq!(diffs(&rows[3]).len(), 8);
}

#[test]
fn repeated_assignments_and_escaped_keys_keep_intermediate_values() {
    let mut r = rule("write", "true");
    let write = json!({"type":"assign","target":"o['k.a']","value":"null"});
    r["then"] = json!([write, write]);
    let before = source(&[r.clone()], "first");
    r["then"][0]["value"] = json!("1");
    let rows = replay(&before, &source(&[r.clone()], "first"), &inputs(), 1);
    assert_eq!(paths(&rows[0]), ["actions[0].value"]);
    r["then"][1]["value"] = json!("2");
    let rows = replay(&before, &source(&[r], "first"), &inputs(), 1);
    assert_eq!(
        paths(&rows[0]),
        [
            "actions[0].value",
            "actions[1].value",
            r#"facts[0].data["k.a"]"#
        ]
    );
    assert_eq!(rows[0]["diffs"][2]["before"], "null");
}

#[test]
fn summaries_are_bounded_without_hiding_later_channels() {
    let old = source(&[rule("r", "false")], "all");
    let mut new = rule("r", "true");
    new["then"] = json!([{"type":"assign","target":"o.x","value":"1"}]);
    let facts = (0..40)
        .map(|i| json!({"type":"order","id":i.to_string(),"data":{}}))
        .collect::<Vec<_>>();
    let suite = json!({"cases":[{"name":"many","facts":facts}]});
    let new = source(&[new], "all");
    let rows = replay(&old, &new, &suite, 1);
    assert_eq!(rows[0]["truncated"], true);
    assert_eq!(diffs(&rows[0]).len(), 4 * 32);
    assert!(paths(&rows[0]).contains(&"facts[0].data.x"));
    let mut suite = suite;
    suite["cases"][0]["facts"]
        .as_array_mut()
        .unwrap()
        .truncate(32);
    let rows = replay(&old, &new, &suite, 1);
    assert_eq!(diffs(&rows[0]).len(), 4 * 32);
    assert_eq!(rows[0]["truncated"], false);
}

#[test]
fn an_insertion_and_swap_do_not_report_identical_positions() {
    let item = |name| rule(name, "o.amount == 1000");
    let old = source(&[item("a"), item("b")], "all");
    let new = source(&[item("added"), item("b"), item("a")], "all");
    let rows = replay(&old, &new, &inputs(), 1);
    assert_eq!(paths(&rows[0]), ["hits[0]", "selected[2]", "selected[0]"]);
    assert!(
        diffs(&rows[0])
            .iter()
            .all(|diff| diff["before"] != diff["after"])
    );
}
