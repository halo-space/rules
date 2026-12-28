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
    let mut output = Vec::new();
    assert!(run(&source, &source, suite, &mut output)?);
    let report: serde_json::Value = serde_json::from_slice(&output)?;
    assert_eq!(report["changed"], 0);
    assert_eq!(
        *calls.lock().expect("test log"),
        [15, 15, 8, 8, 9, 9].map(serde_json::Value::from)
    );
    Ok(())
}

#[test]
fn wide_replay_invokes_each_candidate_once_per_version() -> Result<()> {
    let data = json!({"cases":[{"name":"wide","facts":[
        {"type":"root","id":"root","data":{}},
        {"type":"order","id":"a","data":{"amount":1}},
        {"type":"order","id":"b","data":{"amount":2}},
        {"type":"order","id":"c","data":{"amount":3}}
    ]}]});
    let mut suite = suite::replay(&data.to_string(), 4096)?;
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = calls.clone();
    suite.compiler.register("host.accept", 1, move |args| {
        log.lock().expect("test log").push(args[0].clone());
        Ok(json!(true))
    })?;
    let mut patterns: Vec<_> = (0..255)
        .map(|i| json!({"type":"root","as":format!("p{i}")}))
        .collect();
    patterns.push(json!({"type":"order","as":"a","where":"host.accept(a.amount)"}));
    let source = json!({"schemaVersion":"1.0","id":"wide","policy":"first",
        "rules":[{"id":"wide","when":patterns,"then":[{"type":"event","event":"ok"}]}]
    })
    .to_string();
    let mut output = Vec::new();
    assert!(run(&source, &source, suite, &mut output)?);
    let report: serde_json::Value = serde_json::from_slice(&output)?;
    for side in ["before", "after"] {
        assert_eq!(
            report["cases"][0][side],
            json!({"hits":3,"selected":1,"actions":1})
        );
    }
    assert_eq!(
        *calls.lock().expect("test log"),
        [1, 2, 3, 1, 2, 3].map(serde_json::Value::from)
    );
    Ok(())
}
