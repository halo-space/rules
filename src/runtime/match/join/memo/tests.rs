use serde_json::json;

use super::{Failure, Memo, Predicate, Scope};
use crate::{
    Fact,
    expression::{self, Budget, Expr, Functions},
    limits::{Compile, Run},
    runtime::memory::Memory,
};

#[test]
fn records_depend_on_reached_handles_only() -> Result<(), Failure> {
    let memory = Memory::new(vec![
        Fact::new("row", "a", json!({})),
        Fact::new("row", "b", json!({})),
    ]);
    let handles = memory.candidate_handles("row");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    let first = memory.fact(handles[0]).expect("first candidate");
    scope.insert_fact("a", first);
    scope.insert_fact("b", first);
    let join = expression::parse("a.id == b.id", &Compile::default(), &Functions::default())?;
    let mut predicates = vec![Predicate::Join(join)];
    predicates.extend(std::iter::repeat_n(
        Predicate::Alpha(Expr::Literal(json!(true))),
        48,
    ));
    predicates.push(Predicate::Join(Expr::Literal(json!(false))));

    let mut single = Memo::new(1);
    assert!(!single.matches(handles[0], &predicates, &scope)?);
    assert!(single.0.is_none());

    let mut shared = Memo::new(4);
    for _ in 0..4 {
        for &handle in handles {
            scope.insert_fact("b", memory.fact(handle).expect("candidate"));
            assert!(!shared.matches(handle, &predicates, &scope)?);
        }
    }
    let entries = shared.0.expect("multiple prefixes");
    assert_eq!(entries.len(), 1);
    assert!(entries.contains_key(&handles[0]));
    Ok(())
}
