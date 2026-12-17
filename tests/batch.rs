use std::cell::Cell;

use rules::{Compiler, Engine, Error, ErrorCode, Fact, Limits};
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
    let engine = Engine::from_json(SOURCE)?;
    let seen = Cell::new(0);
    let inputs = [order(true), Fact::new("order", "", json!({})), order(false)]
        .into_iter()
        .inspect(|_| seen.set(seen.get() + 1));
    let batch = engine.batch(inputs);
    assert_eq!(seen.get(), 0);
    let error = batch
        .collect::<Result<Vec<_>, _>>()
        .expect_err("invalid second fact");
    assert_eq!(error.code(), &ErrorCode::InvalidFact);
    assert_eq!(seen.get(), 2);
    assert_eq!(engine.batch(Vec::<Fact>::new()).count(), 0);
    Ok(())
}

#[test]
fn each_group_has_its_own_facts_actions_and_error() -> Result<(), Error> {
    let engine = Engine::from_json(SOURCE)?;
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
        &ErrorCode::DuplicateFactId
    );
    assert_eq!(results[2].as_ref().expect("last decision").updates.len(), 0);
    Ok(())
}

#[test]
fn per_item_limits_are_reset() -> Result<(), Error> {
    let mut compiler = Compiler::with_limits(Limits {
        max_calls: 1,
        max_visits: 1,
        ..Limits::default()
    });
    compiler.register("check", 1, |args| Ok(args[0].clone()))?;
    let engine = compiler.compile(SOURCE.replace("o.active", "check(o.active)"))?;
    for result in engine.batch([order(true), order(true)]) {
        assert_eq!(result?.stats.selected_hits, 1);
    }
    Ok(())
}
