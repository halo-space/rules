mod errors;
mod headers;
mod policy;

use std::fs;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

const ORDERS: &str = include_str!("../../orders/rules.csv");

fn launch(args: &[&str], text: &[u8]) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("halo-table-{}-{id}", std::process::id()));
    fs::create_dir(&dir).expect("fresh test directory");
    let path = dir.join("rules.csv");
    fs::write(&path, text).expect("write sample");
    let result = Command::new(env!("CARGO_BIN_EXE_halo-table"))
        .args(args)
        .arg(path)
        .output();
    fs::remove_dir_all(dir).expect("clean up sample");
    result.expect("run halo-table")
}

fn output(args: &[&str], input: &str) -> Value {
    let result = launch(args, input.as_bytes());
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stderr, [] as [u8; 0]);
    let text = String::from_utf8(result.stdout).expect("UTF-8 output");
    rules::json::decode(text, usize::MAX).expect("valid JSON")
}

#[test]
fn mapping_tracks_disabled_rows_and_compacted_action_indexes() {
    let map = output(&["map", "orders", "priority"], ORDERS);
    assert_eq!(map["columns"][6], "invoke:queue.review");
    assert_eq!(map["rules"][1]["id"], "legacy");
    assert_eq!(map["rules"][2]["row"], 4);
    assert_eq!(
        map["rules"][2]["cells"][6],
        json!({"column":7,"path":"rules[2].then[2]"})
    );
    assert_eq!(
        map["rules"][3]["cells"][3],
        json!({"column":7,"path":"rules[3].then[0]"})
    );
    assert_eq!(
        map["rules"][3]["cells"][4],
        json!({"column":8,"path":"rules[3].then[1]"})
    );
    assert_eq!(map, output(&["map", "orders", "priority"], ORDERS));
}

#[test]
fn multiline_records_keep_logical_rows_quotes_and_trailing_empty_cells() {
    let csv = "\u{feff}when:Order:o,id,assign:o.note,event:done\r\n*,\"a,\"\"雪\"\"\r\nb\",null,\r\n*,r2,false,true\r\n";
    let rules = output(&["doc", "first"], csv);
    assert_eq!(rules["rules"][0]["id"], "a,\"雪\"\r\nb");
    assert_eq!(
        rules["rules"][0]["then"],
        json!([{"type":"assign","target":"o.note","value":"null"}])
    );
    assert_eq!(rules["rules"][1]["then"][0]["value"], "false");
    let map = output(&["map", "doc", "first"], csv);
    assert_eq!(map["rules"][1]["row"], 3);
    assert_eq!(
        map["rules"][1]["cells"][0],
        json!({"column":1,"path":"rules[1].when[0]"})
    );
}

#[test]
fn variable_and_multi_fact_columns_keep_their_binding_scopes() {
    let table = "id,var:large,when:order:o,exists:approval:a,not:hold:h,invoke:notify\nreview,o.amount >= 1000,large,a.orderId == o.id,h.orderId == o.id,true";
    let doc = output(&["orders", "all"], table);
    assert_eq!(
        doc["rules"][0]["when"],
        json!([
            {"type":"order","as":"o","where":"large"},
            {"type":"approval","as":"a","mode":"exists","where":"a.orderId == o.id"},
            {"type":"hold","as":"h","mode":"not","where":"h.orderId == o.id"}
        ])
    );
    let engine = rules::Engine::build(doc).expect("imported multi-fact rule");
    let mut facts = vec![
        rules::Fact::new("order", "1", json!({"amount":1000})),
        rules::Fact::new("approval", "2", json!({"orderId":"1"})),
    ];
    assert_eq!(engine.execute(facts.clone()).unwrap().commands.len(), 1);
    facts.push(rules::Fact::new("hold", "3", json!({"orderId":"1"})));
    assert_eq!(
        engine.execute(facts).unwrap().matched,
        [] as [rules::Matched; 0]
    );
}

#[test]
fn templates_preserve_large_numbers_and_literal_marker_keys() {
    let csv = r#"id,when:order:o,event:done
r,*,"{""n"":123456789012345678901234567890,""m"":{""$serde_json::private::Number"":""123""}}""#;
    let doc = output(&["orders", "all"], csv);
    let payload = &doc["rules"][0]["then"][0]["payload"];
    assert_eq!(payload["n"].to_string(), "123456789012345678901234567890");
    assert_eq!(payload["m"]["$serde_json::private::Number"], "123");
}
