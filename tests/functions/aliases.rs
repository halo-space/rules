mod fields;
mod storage;
mod switch;

use std::sync::{Arc, Mutex};

use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

#[derive(Default)]
struct Calls(Arc<Mutex<Vec<Value>>>);

impl Calls {
    fn compiler(&self, limits: &Limits) -> Result<Compiler, Error> {
        let mut compiler = Compiler::with_limits(*limits);
        let log = Arc::clone(&self.0);
        compiler.register("watch", 1, move |args| {
            log.lock().unwrap().push(args[0].clone());
            Ok(args[0].clone())
        })?;
        Ok(compiler)
    }

    fn take(&self) -> Vec<Value> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

fn rule(condition: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"vars","rules":[{
        "id":"read","vars":[
            {"name":"source","expression":"watch(o.qty)"},
            {"name":"left","expression":"source"},
            {"name":"last","expression":"(left)"},
            {"name":"right","expression":"source"},
            {"name":"separate","expression":"watch(o.qty)"}
        ],
        "when":[{"type":"order","as":"o","where":condition}],"then":[]
    }]})
}

fn order(id: &str, qty: i32) -> Fact {
    Fact::new("order", id, json!({"qty":qty}))
}

#[test]
fn aliases_share_one_call_per_candidate_but_independent_calls_stay_distinct() -> Result<(), Error> {
    let calls = Calls::default();
    let mut limits = Limits::default();
    limits.run.max_calls = 4;
    limits.run.max_vars_bytes = 2;
    let compiler = calls.compiler(&limits)?;
    let engine = compiler.compile(rule(
        "o.qty == 0 || (exists(last) && last == right && left == source && last == separate)",
    ))?;
    assert_eq!(calls.take(), Vec::<Value>::new());
    let result = engine.execute(vec![order("skip", 0), order("a", 1), order("b", 2)])?;
    assert_eq!(result.stats.hits, 3);
    assert_eq!(calls.take(), [json!(1), json!(1), json!(2), json!(2)]);

    let skipped = compiler.compile(rule("o.qty != 0 && last > 1"))?;
    assert_eq!(skipped.execute(order("zero", 0))?.stats.hits, 0);
    assert_eq!(calls.take(), Vec::<Value>::new());
    Ok(())
}

#[test]
fn each_action_observes_current_facts_and_shares_its_own_result() -> Result<(), Error> {
    let calls = Calls::default();
    let mut input = rule("last == right");
    input["rules"][0]["then"] = json!([
        {"type":"event","event":"before","payload":{"a":"{{last}}","b":"{{source}}"}},
        {"type":"assign","target":"o.qty","value":"right + 1"},
        {"type":"invoke","name":"save","args":{"a":"{{source}}","b":"{{last}}"}}
    ]);
    let mut limits = Limits::default();
    limits.run.max_vars_bytes = 1;
    let engine = calls.compiler(&limits)?.compile(input)?;
    let result = engine.execute(order("a", 2))?;
    assert_eq!(result.events[0].payload, json!({"a":2,"b":2}));
    assert_eq!(result.commands[0].args, json!({"a":3,"b":3}));
    assert_eq!(calls.take(), [json!(2), json!(2), json!(2), json!(3)]);
    Ok(())
}

#[test]
fn call_limit_points_to_the_source_and_resets_between_items() -> Result<(), Error> {
    let calls = Calls::default();
    let mut limits = Limits::default();
    limits.run.max_calls = 1;
    limits.run.max_call_bytes = 1;
    let engine = calls
        .compiler(&limits)?
        .compile(rule("last == right && left == source"))?;
    let mut items = engine.batch([vec![order("a", 1), order("b", 2)], vec![order("c", 3)]]);
    let error = items.next().unwrap().unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("rules[0].vars[0].expression"));
    assert_eq!(error.location().unwrap().path(), "function calls");
    assert_eq!(calls.take(), [json!(1)]);
    assert_eq!(items.next().unwrap()?.stats.hits, 1);
    assert_eq!(calls.take(), [json!(3)]);
    Ok(())
}

#[test]
fn every_argument_still_counts_before_an_outer_call() -> Result<(), Error> {
    let calls = Calls::default();
    let mut limits = Limits::default();
    limits.run.max_args_bytes = 6;
    let engine = calls
        .compiler(&limits)?
        .compile(rule("watch([last, right]) == [1, 1]"))?;
    let error = engine.execute(order("a", 1)).unwrap_err();
    assert_eq!(error.location().unwrap().path(), "argument bytes");
    assert_eq!(calls.take(), [json!(1)]);
    Ok(())
}

#[test]
fn earlier_limits_win_and_an_excess_store_stops_later_calls() -> Result<(), Error> {
    let calls = Calls::default();
    let input = rule("last == separate && watch(o.qty) == 1");
    for (max_calls, max_value, vars, resource, index, count) in [
        (0, 8, 0, "function calls", 0, 0),
        (3, 0, 0, "value bytes", 0, 0),
        (3, 8, 0, "variable bytes", 0, 1),
        (3, 8, 1, "variable bytes", 4, 2),
    ] {
        let mut limits = Limits::default();
        limits.run.max_calls = max_calls;
        limits.run.max_value_bytes = max_value;
        limits.run.max_vars_bytes = vars;
        let engine = calls.compiler(&limits)?.compile(input.clone())?;
        let failure = engine.execute(order("a", 1)).unwrap_err();
        assert_eq!(failure.location().unwrap().path(), resource);
        assert_eq!(
            failure.path().unwrap(),
            format!("rules[0].vars[{index}].expression")
        );
        assert_eq!(calls.take(), vec![json!(1); count]);
    }
    Ok(())
}
