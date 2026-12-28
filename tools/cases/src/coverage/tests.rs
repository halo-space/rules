use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use super::run;
use crate::{Result, suite};

#[test]
fn compile_once_and_explain_each_case_once() -> Result<()> {
    let data = json!({
        "stubs":[{"name":"clock.now","arity":0,"value":10}],
        "cases":[
            {"name":"one","facts":[{"type":"order","id":"a","data":{"amount":12}}]},
            {"name":"two","facts":[{"type":"order","id":"a","data":{"amount":9}}]}
        ]
    });
    let mut suite = suite::replay(&data.to_string(), 4096)?;
    let log = Arc::new(Mutex::new(Vec::new()));
    let calls = Arc::clone(&log);
    suite.compiler.register("host.log", 1, move |args| {
        calls.lock().expect("log").push(args[0].clone());
        Ok(args[0].clone())
    })?;
    let source = json!({
        "schemaVersion":"1.0","id":"orders",
        "payloads":[{"name":"cutoff","expression":"host.log(clock.now())"}],
        "rules":[{"id":"check","when":[{"type":"order","as":"o","where":"host.log(o.amount) > cutoff"}],
            "then":[{"type":"assign","target":"o.amount","value":"host.log(0)"}]}]
    });
    let report = run(&source.to_string(), suite)?;
    assert!(report.complete());
    assert_eq!(*log.lock().expect("log"), [10, 12, 0, 9].map(Value::from));
    Ok(())
}
