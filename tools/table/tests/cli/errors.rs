use serde_json::Value;

use super::{ORDERS, launch};

fn reject(args: &[&str], text: &[u8]) -> Value {
    let result = launch(args, text);
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(result.stdout, [] as [u8; 0]);
    serde_json::from_slice(&result.stderr).expect("one diagnostic")
}

fn cell(text: &str, row: usize, column: usize) -> Value {
    let error = reject(&["orders", "all"], text.as_bytes());
    assert_eq!(error["row"], row, "{error}");
    assert_eq!(error["column"], column, "{error}");
    error
}

#[test]
fn a_nested_error_points_to_the_original_column_after_skipped_actions() {
    let invalid = ORDERS.replace("VIP, manual", "{{missing.name}}");
    let error = cell(&invalid, 5, 7);
    assert_eq!(error["path"], "rules[3].then[0].args.reason");
    assert_eq!(error["source"]["path"], error["path"]);
    assert_eq!(error["source"]["ruleId"], "audit");
    assert_eq!(error["source"]["code"], "unknown_expression_reference");
    assert_eq!(reject(&["map", "orders", "all"], invalid.as_bytes()), error);
    let deep = ORDERS.replace("{{o.amount}}", "{{bad.amount}}");
    assert_eq!(
        cell(&deep, 4, 7)["path"],
        "rules[2].then[2].args.items[0].amount"
    );
}

#[test]
fn compiler_checks_disabled_rows_duplicate_ids_and_policy() {
    let disabled = ORDERS.replace("false,*", "false,no.amount > 0");
    assert_eq!(cell(&disabled, 3, 4)["path"], "rules[1].when[0].where");
    let duplicate = ORDERS.replace("audit,20", "review,20");
    assert_eq!(cell(&duplicate, 5, 1)["path"], "rules[3].id");
    let error = reject(&["orders", "bogus"], ORDERS.as_bytes());
    assert_eq!(error["path"], "policy");
    assert!(error.get("row").is_none());
    let bad = "id,when:Order:o,assign:o.id\nr,*,123";
    assert_eq!(cell(bad, 2, 3)["path"], "rules[0].then[0].target");
    let alias = "id,when:Order:o,not:Hold:o\nr,*,*";
    assert_eq!(cell(alias, 2, 3)["path"], "rules[0].when[1].as");
}

#[test]
fn malformed_headers_quotes_widths_and_metadata_are_rejected() {
    for (text, row, column) in [
        ("id,id,when:Order:o\nr,r,*", 1, 2),
        ("id,when:Order\nr,*", 1, 2),
        ("id,when:Order:o,evnt:typo\nr,*,true", 1, 3),
        ("id,when:Order:o\nr", 2, 2),
        ("id,when:Order:o\nr,*,x", 2, 3),
        ("id,when:Order:o\nr, ", 2, 2),
        ("id,when:Order:o\nr,\"unterminated", 2, 2),
        ("id,when:Order:o\nr,\"*\"x", 2, 2),
        ("id,when:Order:o\nr,abc\"d", 2, 2),
        ("id,when:Order:o,rank\nr,*,2147483648", 2, 3),
        ("id,when:Order:o,enabled\nr,*,yes", 2, 3),
        ("id,when:Order:o,event:paid\nr,*,[]", 2, 3),
    ] {
        cell(text, row, column);
    }
    for input in [
        b"".as_slice(),
        b"id,when:Order:o",
        b"id\nr",
        b"when:Order:o\n*",
        b"\xff",
    ] {
        reject(&["orders", "all"], input);
    }
}

#[test]
fn invalid_template_preserves_the_local_json_error() {
    let csv = r#"id,when:Order:o,invoke:log
r,*,"{""items"":[{""a"":1,""a"":2}]}""#;
    let error = cell(csv, 2, 3);
    assert_eq!(error["path"], "rules[0].then[0].args");
    assert_eq!(error["source"]["code"], "invalid_json");
    assert_eq!(error["source"]["path"], "items[0].a");
}

#[test]
fn input_width_and_expanded_output_are_limited_independently() {
    let limit = rules::limits::Compile::default().max_rule_bytes;
    let too_long = vec![b'x'; limit + 1];
    assert!(
        reject(&["orders", "all"], &too_long)["message"]
            .as_str()
            .unwrap()
            .contains("exceeds")
    );
    cell(&"h,".repeat(256), 1, 257);
    let mut text = format!("id,when:order:o,event:{}\n", "a".repeat(32768));
    for index in 0..140 {
        use std::fmt::Write;
        writeln!(text, "r{index},*,true").unwrap();
    }
    assert!(text.len() < limit);
    let error = reject(&["orders", "all"], text.as_bytes());
    assert_eq!(error["source"]["code"], "resource_limit_exceeded");
    assert!(error["row"].as_u64().unwrap() < 140);
}

#[test]
fn deep_templates_are_checked_inside_the_rule_envelope() {
    let sheet = |n| {
        format!(
            r#"id,when:order:o,event:ok
r,*,"{{""items"":{}1{}}}""#,
            "[".repeat(n),
            "]".repeat(n)
        )
    };
    super::output(&["orders", "all"], &sheet(121));
    for n in [122, 124, 127] {
        let failure = cell(&sheet(n), 2, 3);
        assert_eq!(failure["path"], "rules[0].then[0].payload");
    }
}
