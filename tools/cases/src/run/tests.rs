use std::sync::{Arc, Mutex};

use serde_json::json;

use super::check;
use crate::{Result, suite};

#[test]
fn prepare_once_and_execute_each_runtime_case_once() -> Result<()> {
    let rules = json!({
        "schemaVersion":"1.0", "id":"orders",
        "payloads":[{"name":"minimum", "expression":"host.record(10)"}],
        "rules":[{"id":"review","when":[
            {"type":"order","as":"o","where":"host.record(o.amount) >= minimum"}
        ],"then":[{"type":"invoke","name":"queue.review"}]}]
    });
    let mut suite = suite::parse(&json!({"cases":[
        {"name":"wrong expectation","facts":[{"type":"order","id":"A","data":{"amount":11}}],"expect":{"commands":[]}},
        {"name":"fresh input","facts":[{"type":"order","id":"A","data":{"amount":9}}],"expect":{"matched":[]}},
        {"name":"compile only","facts":[],"expect":{"error":{"stage":"compile","code":"invalid_schema"}}}
    ]}).to_string(),4096)?;

    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = calls.clone();
    suite.compiler.register("host.record", 1, move |args| {
        log.lock().expect("test callback log").push(args[0].clone());
        Ok(args[0].clone())
    })?;
    let mut output = Vec::new();
    assert!(!check(&rules.to_string(), suite, &mut output)?);
    let report: serde_json::Value = serde_json::from_slice(&output)?;
    assert_eq!(report["failed"], 2);
    assert_eq!(
        *calls.lock().expect("callback log"),
        [json!(10), json!(11), json!(9)]
    );
    Ok(())
}
