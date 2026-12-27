use rules::{Fact, error::Code};
use serde_json::json;

use super::{engine, failure, limit, limit_at, order, user};

const SHARED: &str = "b.group == a.group && a.group == b.group && b.group == a.other";
const PATTERN: &str = "rules[0].when[1]";

#[test]
fn sharing_a_candidate_path_still_checks_every_previous_value() {
    let facts = vec![
        Fact::new("user", "miss", json!({"group":1,"other":2})),
        Fact::new("user", "hit", json!({"group":1.0,"other":1})),
        order("x", "first", 1),
        order("y", "second", 2),
        order("z", "third", 1),
    ];
    // Two users, three build visits, only two matching orders.
    let decision = engine(SHARED, 10, 7).execute(facts.clone()).unwrap();
    assert_eq!(decision.stats.visits, 7);
    let pairs: Vec<_> = decision
        .matched
        .iter()
        .map(|hit| (hit.bindings["a"].id.as_str(), hit.bindings["b"].id.as_str()))
        .collect();
    assert_eq!(pairs, [("hit", "x"), ("hit", "z")]);
    let err = engine(SHARED, 10, 6).execute(facts).unwrap_err();
    limit_at(&err, "matcher candidate visits", PATTERN);
}

#[test]
fn unsafe_repeated_column_falls_back_for_one_prefix_even_on_a_miss() {
    let mut facts = vec![
        Fact::new("user", "skip", json!({"group":9,"other":100_000})),
        Fact::new("user", "hit", json!({"group":1,"other":1})),
        order("x", "first", 1),
        order("y", "second", 2),
    ];
    // The oversized field forces two scan visits but is short-circuited.
    let decision = engine(SHARED, 5, 7).execute(facts.clone()).unwrap();
    assert_eq!(decision.stats.visits, 7);
    assert_eq!(decision.stats.hits, 1);
    facts[0] = Fact::new("user", "bad", json!({"group":1,"other":100_000}));
    let err = engine(SHARED, 5, 4).execute(facts.clone()).unwrap_err();
    limit_at(&err, "matcher candidate visits", PATTERN);
    limit(
        &engine(SHARED, 5, 5).execute(facts).unwrap_err(),
        "value bytes",
    );
}

#[test]
fn later_unsafe_candidate_keeps_the_first_reached_error() {
    let condition = "b.group == a.group && b.owner == a.id && a.group == b.group && 1 / 0 > 0";
    let scan = condition.replacen("b.group", "b['group']", 1);
    let mut facts = [
        user("a", 1),
        order("first", "a", 1),
        order("last", "long", 1),
    ];
    let early = engine(condition, 5, 3).execute(facts.to_vec()).unwrap_err();
    limit_at(&early, "matcher candidate visits", PATTERN);
    let error = failure(condition, &scan, 5, &facts);
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert!(error.message().contains("division by zero"));
    facts.swap(1, 2);
    limit(&failure(condition, &scan, 5, &facts), "value bytes");
}
