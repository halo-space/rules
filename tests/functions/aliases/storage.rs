use rules::{Error, Limits, error::Code};
use serde_json::{Value, json};

use super::{Calls, order};

fn rule() -> Value {
    let mut vars = (0..12)
        .map(|i| json!({"name":format!("v{i}"),"expression":format!("watch(o.qty * 100 + {i})")}))
        .collect::<Vec<_>>();
    vars.push(json!({"name":"alias","expression":"v11"}));
    vars.push(json!({"name":"skip","expression":"watch(1 / 0)"}));
    json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"read","vars":vars,"when":[{"type":"order","as":"o",
            "where":"o.qty == 0 || (alias == v11 && (o.qty == 1 || list.length([v6,v1,v8,v2,v9,v0,v4,v10,alias]) == 9))"
        }],"then":[]
    }]})
}

#[test]
fn sparse_and_dense_candidates_keep_source_order() -> Result<(), Error> {
    let calls = Calls::default();
    let mut limits = Limits::default();
    limits.run.max_vars_bytes = 27;
    let engine = calls.compiler(&limits)?.compile(rule())?;
    let result = engine.execute(vec![
        order("many", 2),
        order("none", 0),
        order("one", 1),
        order("again", 3),
    ])?;
    assert_eq!(result.stats.hits, 4);
    assert_eq!(
        calls.take(),
        [
            211, 206, 201, 208, 202, 209, 200, 204, 210, 111, 311, 306, 301, 308, 302, 309, 300,
            304, 310
        ]
        .map(Value::from)
    );
    Ok(())
}

#[test]
fn a_failure_on_the_ninth_source_preserves_its_path_and_the_next_item() -> Result<(), Error> {
    let calls = Calls::default();
    let mut limits = Limits::default();
    limits.run.max_vars_bytes = 24;
    let engine = calls.compiler(&limits)?.compile(rule())?;
    let mut results = engine.batch([order("full", 2), order("fresh", 1)]);
    let error = results.next().unwrap().unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), "variable bytes");
    assert_eq!(error.path(), Some("rules[0].vars[10].expression"));
    assert_eq!(
        calls.take(),
        [211, 206, 201, 208, 202, 209, 200, 204, 210].map(Value::from)
    );
    assert_eq!(results.next().unwrap()?.stats.hits, 1);
    assert_eq!(calls.take(), [json!(111)]);
    Ok(())
}

#[test]
fn writes_keep_earlier_operands_live_and_the_next_action_reads_fresh_data() -> Result<(), Error> {
    let calls = Calls::default();
    let mut input = rule();
    input["rules"][0]["then"] = json!([
        {"type":"assign","target":"o.qty","value":"list.length([alias,v1,v2,v3,v4,v5,v6,v7,v8,v11])"},
        {"type":"event","event":"seen","payload":{"value":"{{alias}}"}}
    ]);
    let engine = calls.compiler(&Limits::default())?.compile(input)?;
    let decision = engine.execute(order("a", 1))?;
    assert_eq!(decision.events[0].payload["value"], 1011);
    assert_eq!(
        calls.take(),
        [111, 111, 101, 102, 103, 104, 105, 106, 107, 108, 1011].map(Value::from)
    );
    Ok(())
}
