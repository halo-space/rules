use rules::Limits;

use super::{INDEX, SCAN, build, engine, limit, limit_at, order, user};

const PATTERN: &str = "rules[0].when[1]";
const JOIN: &str = "b.group == a.group && b.owner == a.id";

#[test]
fn candidate_fallback_keeps_construction_visits() {
    let facts = vec![user("a", 1), order("ok", "a", 1), order("skip", "long", 2)];
    // One user, two attempted keys, two ordered comparisons.
    let decision = engine(JOIN, 5, 5)
        .execute(facts.clone())
        .expect("exact visit limit");
    assert_eq!(decision.stats.visits, 5);
    assert_eq!(decision.matched.len(), 1);
    let error = engine(JOIN, 5, 4)
        .execute(facts)
        .expect_err("fallback costs visits");
    limit_at(&error, "matcher candidate visits", PATTERN);
}

#[test]
fn previous_key_falls_back_only_for_its_binding() {
    let facts = vec![
        user("long", 1),
        user("a", 2),
        order("ok", "a", 2),
        order("other", "b", 2),
    ];
    // Two users, two keys, two ordered comparisons, one bucket match.
    let decision = engine(JOIN, 5, 7)
        .execute(facts.clone())
        .expect("exact visit limit");
    assert_eq!(decision.stats.visits, 7);
    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.matched[0].bindings["a"].id, "a");
    let error = engine(JOIN, 5, 6)
        .execute(facts)
        .expect_err("ordered visits counted");
    limit_at(&error, "matcher candidate visits", PATTERN);
}

#[test]
fn visits_precede_evaluation_during_index_fallback() {
    let facts = || vec![user("a", 1), order("o", "long", 1)];
    // First visit the user, then try the oversized key, then scan the order.
    for visits in [1, 2] {
        let error = engine(INDEX, 5, visits).execute(facts()).unwrap_err();
        limit_at(&error, "matcher candidate visits", PATTERN);
    }
    let reached = engine(INDEX, 5, 3).execute(facts()).unwrap_err();
    limit(&reached, "value bytes");
    assert_eq!(engine(SCAN, 5, 2).execute(facts()).unwrap_err(), reached);
}

#[test]
fn binding_growth_after_a_true_predicate_still_belongs_to_the_pattern() {
    let mut limits = Limits::default();
    limits.run.max_bindings = 1;
    for condition in ["b.group > 0", INDEX, SCAN] {
        let facts = vec![user("a", 1), order("x", "a", 1), order("y", "a", 1)];
        let error = build(condition, &limits).execute(facts).unwrap_err();
        limit_at(&error, "partial bindings", PATTERN);
    }
}
