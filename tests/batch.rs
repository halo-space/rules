use std::cell::Cell;

use rules::{Compiler, Engine, Error, Fact, Limits, error::Code};
use serde_json::json;

const SOURCE: &str = r#"{
    "schemaVersion":"1.0","id":"batch",
    "rules":[{"id":"hit","when":[{"type":"order","as":"o","where":"o.active"}],
        "then":[{"type":"assign","target":"o.seen","value":"true"}]}]
}"#;

fn order(active: bool) -> Fact {
    Fact::new("order", "same", json!({"active":active}))
}

#[test]
fn batches_are_lazy_and_stop_when_the_consumer_stops() -> Result<(), Error> {
    let engine = Engine::build(SOURCE)?;
    let seen = Cell::new(0);
    let inputs = [order(true), Fact::new("order", "", json!({})), order(false)]
        .into_iter()
        .inspect(|_| seen.set(seen.get() + 1));
    let batch = engine.batch(inputs);
    assert_eq!(seen.get(), 0);
    let error = batch
        .collect::<Result<Vec<_>, _>>()
        .expect_err("invalid second fact");
    assert_eq!(error.code(), Code::InvalidFact);
    assert_eq!(seen.get(), 2);
    assert_eq!(engine.batch(Vec::<Fact>::new()).count(), 0);
    Ok(())
}

#[test]
fn batch_admission_is_lazy_and_independent() -> Result<(), Error> {
    let engine = Engine::build(SOURCE)?;
    let seen = Cell::new(0);
    let inputs = [order(true), Fact::new("order", "", json!({})), order(false)]
        .into_iter()
        .inspect(|_| seen.set(seen.get() + 1));
    let mut checks = engine.check_batch(inputs);
    assert_eq!(seen.get(), 0);
    assert!(checks.next().expect("first admission").is_ok());
    assert_eq!(seen.get(), 1);
    assert_eq!(
        checks.next().expect("second admission").unwrap_err().code(),
        Code::InvalidFact
    );
    assert_eq!(seen.get(), 2);
    assert!(checks.next().expect("third admission").is_ok());
    assert_eq!(seen.get(), 3);
    assert!(checks.next().is_none());
    Ok(())
}

#[test]
fn each_group_has_its_own_facts_actions_and_error() -> Result<(), Error> {
    let engine = Engine::build(SOURCE)?;
    let inputs = [
        vec![order(true)],
        vec![order(true), order(false)],
        vec![order(false)],
    ];
    let results: Vec<_> = engine.batch(inputs.clone()).collect();
    assert_eq!(results, inputs.map(|facts| engine.execute(facts)));
    assert_eq!(
        results[0].as_ref().expect("first decision").updates.len(),
        1
    );
    assert_eq!(
        results[1].as_ref().expect_err("duplicate").code(),
        Code::DuplicateFactId
    );
    assert_eq!(results[2].as_ref().expect("last decision").updates.len(), 0);
    Ok(())
}

#[test]
fn per_item_limits_are_reset() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_calls = 1;
    limits.run.max_visits = 1;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("check", 1, |args| Ok(args[0].clone()))?;
    let engine = compiler.compile(SOURCE.replace("o.active", "check(o.active)"))?;
    for result in engine.batch([order(true), order(true)]) {
        assert_eq!(result?.stats.selected, 1);
    }
    Ok(())
}

#[test]
fn borrowed_batches_preserve_group_boundaries_and_stop_on_demand() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_facts = 2;
    let engine = Compiler::with_limits(limits).compile(SOURCE)?;
    let other = || Fact::new("order", "other", json!({"active":true}));
    let facts = [order(true), other(), order(false), order(true), other()];
    engine.check_batch(&facts).collect::<Result<(), _>>()?;
    let duplicate = engine.check(&facts[2..4]).unwrap_err();
    assert_eq!(duplicate.path(), Some("facts[1].id"));
    let pulled = Cell::new(0);
    let groups = facts.chunks(2).inspect(|_| pulled.set(pulled.get() + 1));
    let mut checks = engine.check_batch(groups);
    assert_eq!(pulled.get(), 0);
    assert_eq!(checks.next(), Some(Ok(())));
    assert_eq!(checks.next(), Some(Err(duplicate.clone())));
    drop(checks);
    assert_eq!(pulled.get(), 2);

    let results: Vec<_> = engine.check_batch(facts.chunks(2)).collect();
    assert_eq!(results, [Ok(()), Err(duplicate), Ok(())]);
    assert_eq!(engine.batch(facts).collect::<Result<Vec<_>, _>>()?.len(), 5);
    Ok(())
}
