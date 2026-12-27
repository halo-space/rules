use rules::error::{Code, Phase};
use rules::observer::{Collector, Event};
use rules::{Cache, Compiler, Error, Fact, Limits};
use serde_json::{Value, json};

fn compiler(bytes: usize) -> Compiler {
    let mut limits = Limits::default();
    limits.run.max_vars_bytes = bytes;
    Compiler::with_limits(limits)
}

fn definition(expressions: &[&str], condition: &str) -> Value {
    let vars = expressions
        .iter()
        .enumerate()
        .map(|(i, expr)| json!({"name":format!("v{i}"), "expression":expr}))
        .collect::<Vec<_>>();
    json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"check", "vars":vars,
        "when":[{"type":"order","as":"o","where":condition}],"then":[]
    }]})
}

fn check(error: &Error, index: usize) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("check"));
    let location = error.location().unwrap();
    assert_eq!(
        (location.phase(), location.path()),
        (Phase::Limit, "variable bytes")
    );
    assert_eq!(
        error.path().unwrap(),
        format!("rules[0].vars[{index}].expression")
    );
}

#[test]
fn exact_bytes_include_escapes_and_copied_projections() -> Result<(), Error> {
    let text = "雪\n\"\\";
    let fact = || Fact::new("order", "a", json!({"text":text}));
    let input = definition(&["[o.text]", "v0[0]", "v1"], "exists(v2) && v1 == v2");
    let total =
        serde_json::to_vec(&[text]).unwrap().len() + serde_json::to_vec(text).unwrap().len();
    let cache = Cache::new(2)?;
    let tight = compiler(total - 1).compile_cached(input.clone(), &cache)?;
    let exact = compiler(total).compile_cached(input, &cache)?;
    assert_eq!(cache.len(), 1);
    assert_eq!(exact.limits().max_vars_bytes, total);
    assert_eq!(exact.execute(fact())?.stats.hits, 1);
    check(&tight.execute(fact()).unwrap_err(), 1);
    Ok(())
}

#[test]
fn zero_allows_borrowed_fields_payloads_and_skipped_work() -> Result<(), Error> {
    let mut input = definition(
        &["o.data", "v0.qty", "settings.n", "v1", "1 / 0"],
        "v3 == v2 && (true || exists(v4))",
    );
    input["payloads"] = json!([{"name":"settings","value":{"n":3}}]);
    assert_eq!(
        compiler(0)
            .compile(input)?
            .execute(super::order("a", 3))?
            .stats
            .hits,
        1
    );
    for expr in ["o", "o.type", "o.id", "1", "[o.qty]", "o.qty + 1"] {
        let engine = compiler(0).compile(definition(&[expr], "exists(v0)"))?;
        check(&engine.execute(super::order("a", 3)).unwrap_err(), 0);
    }
    Ok(())
}

#[test]
fn nested_stores_report_the_first_failing_declaration() -> Result<(), Error> {
    let engine =
        compiler(3).compile(definition(&["[o.qty]", "v0", "list.length(v1)"], "v2 == 1"))?;
    let bad = || super::order("bad", 10);
    let fact = bad();
    engine.check(&fact)?;
    let error = engine.execute(fact).unwrap_err();
    check(&error, 0);
    assert_eq!(*engine.explain(bad()).unwrap_err().error, error);
    let mut log = Collector::new();
    assert_eq!(
        engine.execute_with_observer(bad(), &mut log).unwrap_err(),
        error
    );
    assert!(matches!(
        log.events(),
        [Event::Start { .. }, Event::Error { .. }]
    ));
    let mut batch = engine.batch([bad(), super::order("next", 1)]);
    assert_eq!(batch.next().unwrap().unwrap_err(), error);
    check(&batch.next().unwrap().unwrap_err(), 2);
    Ok(())
}

#[test]
fn charges_reset_across_candidates_prefixes_and_items() -> Result<(), Error> {
    let mut input = definition(
        &["[o.qty]", "o.qty == 1"],
        "exists(v0) && (o.qty == 0 || v1)",
    );
    input["rules"][0]["when"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"type":"user","as":"u"}));
    let engine = compiler(7).compile(input)?;
    let facts = || {
        vec![
            Fact::new("user", "u", json!({})),
            Fact::new("user", "v", json!({})),
            super::order("a", 0),
            super::order("b", 1),
            super::order("c", 1),
        ]
    };
    let mut items = engine.batch([
        facts(),
        vec![Fact::new("user", "u", json!({})), super::order("big", 100)],
        facts(),
    ]);
    assert_eq!(items.next().unwrap()?.stats.hits, 6);
    check(&items.next().unwrap().unwrap_err(), 1);
    assert_eq!(items.next().unwrap()?.stats.hits, 6);
    Ok(())
}

#[test]
fn action_fields_share_a_single_allowance() -> Result<(), Error> {
    let mut input = definition(&["[o.qty]", "[o.qty]"], "exists(v0)");
    input["rules"][0]["then"] = json!([{"type":"event","event":"seen","payload":{
        "a":"{{v0}}", "b":"{{v1}}"}}]);
    let engine = compiler(5).compile(input)?;
    let mut log = Collector::new();
    check(
        &engine
            .execute_with_observer(super::order("a", 1), &mut log)
            .unwrap_err(),
        1,
    );
    assert!(matches!(
        log.events(),
        [Event::Start { .. }, Event::Hit { .. }, Event::Error { .. }]
    ));
    Ok(())
}
