use rules::limits::Compile;

use super::table;

const CSV: &str = "id,when:order:o,event:notice\nr1,*,true\nr2,*,\n";

#[test]
fn exact_compact_bytes_include_rule_separators() {
    let mut limits = Compile::default();
    let expected = table("orders", "all", CSV, limits).unwrap();
    limits.max_rule_bytes = expected.rules.len();
    let exact = table("orders", "all", CSV, limits).unwrap();
    assert_eq!(expected.rules, exact.rules);
    limits.max_rule_bytes -= 1;
    let error = table("orders", "all", CSV, limits)
        .err()
        .expect("one byte over budget");
    let info = serde_json::to_value(error).unwrap();
    assert_eq!(info["row"], 3);
    assert_eq!(info["source"]["code"], "resource_limit_exceeded");
}

#[test]
fn rule_count_and_compiler_limits_retain_coordinates() {
    let mut limits = Compile {
        max_rules: 1,
        ..Compile::default()
    };
    let error = table("orders", "all", CSV, limits)
        .err()
        .expect("second rule is over budget");
    assert_eq!(serde_json::to_value(error).unwrap()["row"], 3);
    limits.max_rules = 2;
    limits.max_actions = 0;
    let error = table("orders", "all", CSV, limits)
        .err()
        .expect("first action is over budget");
    let info = serde_json::to_value(error).unwrap();
    assert_eq!(info["row"], 2);
    assert_eq!(info["column"], 3);
    assert_eq!(info["path"], "rules[0].then[0]");
}

#[test]
fn empty_actions_only_consume_target_expression_limits() {
    let text = "id,assign:o.x,when:order:o,assign:o.item,event:tag,invoke:log\nr,,*,,,";
    let mut limits = Compile {
        max_actions: 0,
        max_expression_bytes: "o.item".len(),
        ..Compile::default()
    };
    let output = table("orders", "all", text, limits).unwrap();
    let plain = table("orders", "all", "id,when:order:o\nr,*", limits).unwrap();
    assert_eq!(output.rules, plain.rules);

    limits.max_expression_bytes -= 1;
    let error = table("orders", "all", text, limits)
        .err()
        .expect("target exceeds byte limit");
    let info = serde_json::to_value(error).unwrap();
    assert_eq!(info["row"], 1);
    assert_eq!(info["column"], 4);
    assert_eq!(info["source"]["code"], "resource_limit_exceeded");
    assert_eq!(info["source"]["location"]["path"], "expression bytes");
    assert!(info.get("path").is_none());
}
