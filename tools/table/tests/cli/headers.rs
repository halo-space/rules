use serde_json::json;

use super::{errors::reject, output};

#[test]
fn invalid_targets_identify_the_header_in_both_modes() {
    for target in [
        "o..bad",
        "o",
        "o.id",
        "o.type",
        "o['id']",
        "o.data",
        "o[0].x",
        "o.data[0]",
        "o.items[-1]",
        "o?.x",
        "o.items?[0]",
        "missing.x",
        "v.x",
        "a.x",
        "h.x",
    ] {
        let text = format!(
            "id,event:done,assign:o.value,assign:{target},when:order:o,var:v,exists:approval:a,not:hold:h\nr1,,,,*,1,*,*\nr2,,, ,*,2,*,*"
        );
        let error = reject(&["orders", "all"], text.as_bytes());
        assert_eq!(error["row"], 1, "{target}");
        assert_eq!(error["column"], 4, "{target}");
        assert_eq!(
            error["source"]["code"], "action_target_not_found",
            "{target}"
        );
        assert!(error["message"].as_str().unwrap().contains(target));
        assert!(error.get("path").is_none());
        assert_eq!(error["source"].get("ruleId"), Some(&json!(null)));
        assert_eq!(error["source"].get("path"), Some(&json!(null)));
        assert_eq!(error, reject(&["map", "orders", "all"], text.as_bytes()));
    }
}

#[test]
fn first_bad_target_precedes_rows_even_when_populated() {
    let header = "id,assign:o.id,when:order:o,assign:x.bad";
    for suffix in ["", "\nr,123,*,456", "\nr,,*,", "\nr,\"unterminated"] {
        let error = reject(&["orders", "all"], format!("{header}{suffix}").as_bytes());
        assert_eq!(error["row"], 1);
        assert_eq!(error["column"], 2);
        assert_eq!(error["source"]["code"], "action_target_not_found");
        assert!(error["message"].as_str().unwrap().contains("o.id"));
    }
}

#[test]
fn empty_and_repeated_columns_keep_source_and_execution_order() {
    let csv = r#"id,assign:o.status,assign:o.status,event:notice,assign:o.status,invoke:log,event:notice,invoke:log,"assign:o.items[0]['a,b']",assign:o.data.id,when:order:o
none,,,,,,,,,,*
some,'a',,true,'b',true,true,true,,,*
"#;
    let rules = output(&["orders", "first"], csv);
    assert_eq!(rules["rules"][0]["then"], json!([]));
    assert_eq!(
        rules["rules"][1]["then"],
        json!([
            {"type":"assign","target":"o.status","value":"'a'"},
            {"type":"event","event":"notice"},
            {"type":"assign","target":"o.status","value":"'b'"},
            {"type":"invoke","name":"log"},
            {"type":"event","event":"notice"},
            {"type":"invoke","name":"log"}
        ])
    );
    let map = output(&["map", "orders", "first"], csv);
    assert_eq!(map["columns"][8], "assign:o.items[0]['a,b']");
    assert_eq!(
        map["rules"][0]["cells"],
        json!([
            {"column":1,"path":"rules[0].id"}, {"column":11,"path":"rules[0].when[0]"}
        ])
    );
    let cells = &map["rules"][1]["cells"];
    for (i, col) in [2, 4, 5, 6, 7, 8].into_iter().enumerate() {
        assert_eq!(
            cells[i + 1],
            json!({"column":col,"path":format!("rules[1].then[{i}]")})
        );
    }
}

#[test]
fn invalid_value_still_points_to_its_data_cell() {
    let csv = "id,assign:o.x,when:order:o,event:ok,assign:o.x\nr1,,*,false,\nr2,,*,true,missing.x";
    let error = reject(&["orders", "all"], csv.as_bytes());
    assert_eq!(error["row"], 3);
    assert_eq!(error["column"], 5);
    assert_eq!(error["path"], "rules[1].then[1].value");
    assert_eq!(error["source"]["path"], error["path"]);
    assert_eq!(error["source"]["ruleId"], "r2");
}
