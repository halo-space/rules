use serde_json::json;
use std::sync::{Arc, Mutex};

use super::run;
use crate::{Result, suite};

#[test]
fn both_versions_share_frozen_stubs_and_execute_once_per_input() -> Result<()> {
    let data = json!({
        "stubs":[{"name":"clock.now","arity":0,"value":15},{"name":"lookup.score","arity":1,"value":7}],
        "cases":[
            {"name":"first","facts":[{"type":"order","id":"a","data":{"score":8}}]},
            {"name":"second","facts":[{"type":"order","id":"a","data":{"score":9}}]}
        ]
    });
    let mut suite = suite::replay(&data.to_string(), 4096)?;
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = calls.clone();
    suite.compiler.register("host.log", 1, move |args| {
        log.lock().expect("test log").push(args[0].clone());
        Ok(args[0].clone())
    })?;
    let source = json!({
        "schemaVersion":"1.0", "id":"orders",
        "payloads":[{"name":"now","expression":"host.log(clock.now())"}],
        "rules":[{"id":"review","when":[{"type":"order","as":"o","where":"host.log(o.score) + lookup.score(o.id) >= now"}],
            "then":[{"type":"assign","target":"o.score","value":"0"},{"type":"invoke","name":"queue.review"}]}]
    }).to_string();
    let report = run(&source, &source, suite)?;
    assert_eq!(report.changed, 0);
    assert_eq!(
        *calls.lock().expect("test log"),
        [15, 15, 8, 8, 9, 9].map(serde_json::Value::from)
    );
    Ok(())
}
