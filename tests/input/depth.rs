use rules::{
    Compiler, Engine, Fact, Limits,
    error::{Code, Phase},
    observer::{Collector, Event},
};
use serde_json::{Value, json};

use super::rule;

fn arrays(n: usize) -> Value {
    (0..n).fold(Value::Null, |child, _| Value::Array(vec![child]))
}

// Construct by moving the child. A recursive clone here would test the caller.
fn item(depth: usize) -> Fact {
    let mut data = json!({});
    data["x"] = arrays(depth - 1);
    Fact::new("item", "a", data)
}

#[test]
fn admission_counts_data_once_and_precedes_observation() {
    let engine = Engine::build(rule("true")).unwrap();
    let valid = item(127);
    engine.check(&valid).unwrap();
    assert_eq!(engine.execute(valid).unwrap().matched.len(), 1);

    let input = || vec![Fact::new("other", "a", json!({})), item(128)];
    let facts = input();
    let error = engine.check(&facts).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("facts[1].data"));
    let location = error.location().unwrap();
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), "fact depth");
    assert_eq!(engine.execute(facts).unwrap_err(), error);
    let failure = engine.explain(input()).unwrap_err();
    assert_eq!(*failure.error, error);
    assert_eq!(failure.steps, []);

    let mut observer = Collector::new();
    let result = engine.execute_with_observer(input(), &mut observer);
    assert_eq!(result.unwrap_err(), error);
    assert_eq!(observer.events(), []);
}

#[test]
fn deep_rejections_release_unchecked_siblings_and_keep_the_first_error() {
    let engine = Engine::build(rule("true")).unwrap();
    let invalid = Fact::new("item", "", json!({}));
    let group = vec![invalid, item(20_000)];
    let error = engine.check(group.as_slice()).unwrap_err();
    assert_eq!(engine.execute(group).unwrap_err(), error);
    assert_eq!(error.code(), Code::InvalidFact);
    assert_eq!(error.path(), Some("facts[0].id"));

    let mut limits = Limits::default();
    limits.run.max_facts = 0;
    let engine = Compiler::with_limits(limits).compile(rule("true")).unwrap();
    let deep = item(20_000);
    let error = engine.check(&deep).unwrap_err();
    assert_eq!(engine.check(deep).unwrap_err(), error);
    assert_eq!(error.location().unwrap().path(), "facts");
}

#[test]
fn batch_items_recover_after_a_deep_object() {
    let engine = Engine::build(rule("true")).unwrap();
    let inputs = || {
        let mut data = Value::Null;
        for _ in 0..20_000 {
            let mut parent = json!({"keep":true});
            parent["next"] = data;
            data = parent;
        }
        [Fact::new("item", "a", data), item(1)]
    };
    let facts = inputs();
    let error = engine.check(&facts[0]).unwrap_err();
    let mut checks = engine.check_batch(&facts);
    assert_eq!(checks.next(), Some(Err(error.clone())));
    assert_eq!(checks.next(), Some(Ok(())));
    drop(checks);

    // Owned checks and execution both take over disposal, even on rejection.
    let mut owned = engine.check_batch(inputs());
    assert_eq!(owned.next(), Some(Err(error.clone())));
    assert_eq!(owned.next(), Some(Ok(())));
    let mut runs = engine.batch(facts);
    assert_eq!(error.location().unwrap().path(), "fact depth");
    assert_eq!(runs.next().unwrap().unwrap_err(), error);
    assert_eq!(runs.next().unwrap().unwrap().matched.len(), 1);
}

#[test]
fn assignment_counts_enclosing_fields_and_indexes() {
    let mut compiler = Compiler::new();
    compiler.register("make", 0, |_| Ok(arrays(64))).unwrap();
    let build = |target: String| {
        let mut source = rule("true");
        source["rules"][0]["then"] = json!([{"type":"assign","target":target,"value":"make()"}]);
        compiler.compile(source).unwrap()
    };

    let at_limit = build(format!("i.data.x{}", "[0]".repeat(62)));
    assert_eq!(at_limit.execute(item(63)).unwrap().updates.len(), 1);
    let too_deep = build(format!("i.x{}", "[0]".repeat(63)));
    let mut trace = Collector::new();
    let error = too_deep
        .execute_with_observer(item(64), &mut trace)
        .unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), "fact depth");
    assert_eq!(error.path(), Some("rules[0].then[0]"));
    assert_eq!(error.rule_id(), Some("check"));
    assert!(matches!(
        trace.events(),
        [Event::Start { .. }, Event::Hit { .. }, Event::Error { .. }]
    ));
    let missing = too_deep.execute(item(63)).unwrap_err();
    assert_eq!(missing.code(), Code::ActionTargetNotFound);

    let field = build(format!("i.x{}.new", "[0]".repeat(62)));
    let mut fact = item(1);
    fact.data["x"] = (0..62).fold(json!({}), |v, _| Value::Array(vec![v]));
    let error = field.execute(fact).unwrap_err();
    assert_eq!(error.location().unwrap().path(), "fact depth");
}
