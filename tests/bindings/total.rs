use std::sync::{Arc, Mutex};

use rules::{
    Cache, Compiler, Error, Fact, Limits,
    error::{Code, Phase},
    observer::{Collector, Event},
};
use serde_json::{Value, json};

fn limits(total: usize) -> Limits {
    let mut limits = Limits::default();
    limits.run.max_total_bindings = total;
    limits
}

fn source(pattern: &Value) -> Value {
    json!({"schemaVersion":"1.0","id":"orders","policy":"first","rules":[
        {"id":"off","enabled":false,"when":[{"type":"a","as":"z"}],"then":[]},
        {"id":"on","when":[{"type":"a","as":"a"},pattern],
         "then":[{"type":"event","event":"selected"}]}
    ]})
}

fn facts(n: usize) -> Vec<Fact> {
    (1..=n)
        .map(|k| Fact::new("a", k.to_string(), json!({"k":k})))
        .collect()
}

fn check(error: &Error, resource: &str, attempted: usize) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("on"));
    assert_eq!(error.path(), Some("rules[1].when[1]"));
    let location = error.location().unwrap();
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), resource);
    assert!(error.message().ends_with(&format!("attempted {attempted}")));
}

#[test]
fn product_is_admitted_as_a_whole_before_selection() -> Result<(), Error> {
    let rule = source(&json!({"type":"a","as":"b","where":"true"}));
    let mut config = limits(5);
    config.run.max_hits = 0;
    let engine = Compiler::with_limits(config).compile(rule.clone())?;
    let mut log = Collector::new();
    let error = engine
        .execute_with_observer(facts(2), &mut log)
        .unwrap_err();
    check(&error, "bindings", 6);
    assert!(matches!(
        log.events(),
        [Event::Start { .. }, Event::Error { .. }]
    ));
    let failure = engine.explain(facts(2)).unwrap_err();
    assert_eq!(*failure.error, error);
    assert_eq!(failure.steps.len(), 2);
    assert_eq!(failure.steps[0].bindings, Some(2));
    let step = &failure.steps[1];
    assert_eq!(
        (step.rule, step.pattern, step.candidates, step.bindings),
        (1, 1, 2, None)
    );

    config.run.max_bindings = 3;
    let engine = Compiler::with_limits(config).compile(rule.clone())?;
    check(
        &engine.execute(facts(2)).unwrap_err(),
        "partial bindings",
        4,
    );

    let engine = Compiler::with_limits(limits(6)).compile(rule)?;
    let decision = engine.execute(facts(2))?;
    assert_eq!(decision.stats.bindings, 6);
    assert_eq!(decision.stats.visits, 4);
    assert_eq!(decision.stats.hits, 4);
    assert_eq!(decision.stats.selected, 1);
    assert_eq!(decision.matched[0].bindings["a"].id, "1");
    assert_eq!(decision.matched[0].bindings["b"].id, "1");
    Ok(())
}

#[test]
fn only_surviving_prefixes_count() -> Result<(), Error> {
    for (mode, condition, visits) in [
        ("exists", "true", 3),
        ("not", "false", 4),
        ("exists", "b.k == a.k", 5),
        ("not", "b.k > a.k + 2", 6),
    ] {
        let rule = source(&json!({"type":"a","as":"b","mode":mode,"where":condition}));
        let engine = Compiler::with_limits(limits(4)).compile(rule.clone())?;
        let result = engine.execute(facts(2))?;
        assert_eq!((result.stats.bindings, result.stats.visits), (4, visits));
        assert_eq!(result.matched[0].bindings.len(), 1);
        let engine = Compiler::with_limits(limits(3)).compile(rule)?;
        check(&engine.execute(facts(2)).unwrap_err(), "bindings", 4);
    }
    for (mode, condition) in [("one", "false"), ("exists", "false"), ("not", "true")] {
        let rule = source(&json!({"type":"a","as":"b","mode":mode,"where":condition}));
        let engine = Compiler::with_limits(limits(2)).compile(rule)?;
        let result = engine.execute(facts(2))?;
        assert_eq!((result.stats.bindings, result.stats.hits), (2, 0));
    }
    Ok(())
}

#[test]
fn scan_and_index_stop_at_the_first_rejected_row() -> Result<(), Error> {
    for lookup in ["b.k == a.k", "b.k + 0 == a.k"] {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let trace = calls.clone();
        let mut compiler = Compiler::with_limits(limits(4));
        compiler.register("visit", 1, move |args| {
            trace.lock().unwrap().push(args[0].clone());
            Ok(json!(true))
        })?;
        let engine = compiler.compile(source(&json!({
            "type":"a","as":"b","where":format!("{lookup} && visit(a.k)")
        })))?;
        check(&engine.execute(facts(3)).unwrap_err(), "bindings", 5);
        assert_eq!(*calls.lock().unwrap(), [json!(1), json!(2)]);
    }
    Ok(())
}

#[test]
fn earlier_visits_and_predicates_win() -> Result<(), Error> {
    let rule = source(&json!({"type":"a","as":"b","where":"b.k == a.k && 1 / 0 > 1"}));
    let mut config = limits(1);
    config.run.max_visits = 1;
    let engine = Compiler::with_limits(config).compile(rule.clone())?;
    check(
        &engine.execute(facts(1)).unwrap_err(),
        "matcher candidate visits",
        2,
    );
    let engine = Compiler::with_limits(limits(1)).compile(rule)?;
    let error = engine.execute(facts(1)).unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.path(), Some("rules[1].when[1].where"));
    Ok(())
}

#[test]
fn rules_share_one_counter_but_cached_engines_and_batch_items_do_not() -> Result<(), Error> {
    let cache = Cache::new(1)?;
    let rule = json!({"schemaVersion":"1.0","id":"orders","rules":[
        {"id":"one","when":[{"type":"a","as":"a"}],"then":[]},
        {"id":"two","when":[{"type":"a","as":"b","where":"true"}],"then":[]}
    ]});
    let compile = |n| Compiler::with_limits(limits(n)).compile_cached(rule.clone(), &cache);
    let engine = compile(2)?;
    let wide = compile(4)?;
    assert_eq!(cache.len(), 1);
    let pair = facts(2);
    engine.check(&pair)?;
    let [first, second, third] = engine
        .batch([facts(1), pair, facts(1)])
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let error = second.unwrap_err();
    assert_eq!(error.rule_id(), Some("two"));
    assert_eq!(error.path(), Some("rules[1].when[0]"));
    assert_eq!(error.location().unwrap().path(), "bindings");
    assert_eq!(first?, third?);
    assert_eq!(wide.execute(facts(2))?.stats.bindings, 4);
    let zero = compile(0)?;
    assert_eq!(zero.execute(facts(0))?.stats.bindings, 0);
    assert_eq!(
        zero.execute(facts(1)).unwrap_err().path(),
        Some("rules[0].when[0]")
    );
    Ok(())
}
