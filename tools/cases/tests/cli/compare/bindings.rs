use super::*;

#[test]
fn only_retained_patterns_contribute_to_identity() {
    let mut r = json!({"id":"review","when":[
        {"type":"order","as":"found","mode":"exists"},
        {"type":"hold","as":"blocked","mode":"not"}
    ],"then":[{"type":"event","event":"review"}]});
    let empty = source(&[r.clone()], "all");
    r["when"][0]["as"] = json!("other");
    let rows = replay(&empty, &source(&[r], "all"), &inputs(), 0);
    assert_eq!(rows[0]["after"], json!({"hits":1,"selected":1,"actions":1}));
}

#[test]
fn reordering_patterns_preserves_identity_and_reports_selection_order() {
    let mut r = json!({"id":"pair","when":[
        {"type":"order","as":"z"}, {"type":"order","as":"a"}
    ],"then":[{"type":"event","event":"pair"}]});
    let old = source(&[r.clone()], "all");
    r["when"].as_array_mut().unwrap().reverse();
    let rows = replay(&old, &source(&[r], "all"), &inputs(), 1);
    assert_eq!(
        paths(&rows[0]),
        ["selected[2]", "selected[1]", "actions[2]", "actions[1]"]
    );
    let preview = diffs(&rows[0])[0]["before"].as_str().unwrap();
    assert!(preview.contains(r#""bindings":{"a":1,"z":0}"#), "{preview}");
}

#[test]
fn changed_suffix_is_visible_even_when_both_previews_are_identical() {
    let suite = json!({"cases":[{"name":"wide","facts":[
        {"type":"root","id":"root","data":{}},
        {"type":"order","id":"a","data":{}},
        {"type":"order","id":"b","data":{}},
        {"type":"order","id":"c","data":{}}
    ]}]});
    let version = |skip: &str| {
        let mut patterns: Vec<_> = (0..63)
            .map(|i| json!({"type":"root","as":format!("p{i}")}))
            .collect();
        patterns.push(json!({"type":"order","as":"z","where":format!("z.id != '{skip}'")}));
        source(&[json!({"id":"wide","when":patterns,"then":[]})], "first")
    };
    let rows = replay(&version("c"), &version("b"), &suite, 1);
    assert_eq!(paths(&rows[0]), ["hits[1]", "hits[1]"]);
    let changes = diffs(&rows[0]);
    assert_eq!(changes[0]["kind"], "removed");
    assert_eq!(changes[1]["kind"], "added");
    assert_eq!(changes[0]["before"], changes[1]["after"]);
}

#[test]
fn a_million_logical_entries_fit_but_one_more_fails_on_either_side() {
    let mut patterns: Vec<_> = (0..249)
        .map(|i| json!({"type":"root","as":format!("p{i}")}))
        .collect();
    patterns.push(json!({"type":"order","as":"a"}));
    let wide = json!({"id":"wide","when":patterns,"then":[]});
    let extra = json!({"id":"extra","when":[{"type":"root","as":"r"}],"then":[]});
    let full = source(std::slice::from_ref(&wide), "first");
    let over = source(&[wide, extra], "first");
    let mut facts = vec![json!({"type":"root","id":"root","data":{}})];
    facts.extend((0..4000).map(|i| json!({"type":"order","id":i.to_string(),"data":{}})));
    let suite = json!({"cases":[{"name":"limit","facts": facts}]});
    let rows = replay(&full, &full, &suite, 0);
    assert_eq!(
        rows[0]["before"],
        json!({"hits":4000,"selected":1,"actions":0})
    );
    let text = suite.to_string();
    for (old, new, side) in [(&over, &full, "old"), (&full, &over, "new")] {
        let output = launch(old, Mode::Compare(new), &text);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(output.stdout, b"");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            format!("limit ({side}): comparison exceeds 1000000 binding entries per batch\n")
        );
    }
}
