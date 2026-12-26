use rules::error::Code;

use super::{INDEX, SCAN, engine, failure, limit, order, user};

#[test]
fn reversed_operands_preserve_the_first_read_error() {
    let facts = [user("abcdefgh", 1), order("b", "xxxxx", 1)];
    let current = failure(INDEX, SCAN, 5, &facts);
    let previous = failure("a.id == b.owner", "a.id == b.data['owner']", 5, &facts);
    limit(&current, "value bytes");
    limit(&previous, "value bytes");
    assert_ne!(current.message(), previous.message());
}

#[test]
fn later_unsafe_keys_do_not_preempt_a_residual_error() {
    let indexed = "b.owner == a.id && 1 / 0 > 0";
    let scan = "b['owner'] == a.id && 1 / 0 > 0";
    let mut facts = [
        user("a", 1),
        order("first", "a", 1),
        order("last", "long", 1),
    ];
    let error = failure(indexed, scan, 5, &facts);
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.path(), Some("rules[0].when[1].where"));
    assert!(error.message().contains("division by zero"));
    facts.swap(1, 2);
    limit(&failure(indexed, scan, 5, &facts), "value bytes");
}

#[test]
fn composite_keys_fail_only_when_the_operand_is_reached() {
    let indexed = "b.group == a.group && b.owner == a.id";
    let scan = "b['group'] == a.group && b.owner == a.id";
    for (id, owner) in [("a", "long"), ("long", "a")] {
        let skipped = vec![user(id, 1), order("b", owner, 2)];
        let reached = vec![user(id, 1), order("b", owner, 1)];
        let error = failure(indexed, scan, 5, &reached);
        limit(&error, "value bytes");
        let runner = engine(indexed, 5, 100);
        let mut batch = runner.batch([skipped.clone(), reached, skipped]);
        let first = batch.next().unwrap().expect("skipped second key");
        assert_eq!(first.matched.len(), 0);
        assert_eq!(batch.next(), Some(Err(error)));
        assert_eq!(batch.next(), Some(Ok(first)));
    }
}
