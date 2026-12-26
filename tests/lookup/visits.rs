use super::{engine, limit, order, user};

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
    limit(&error, "matcher candidate visits");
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
    limit(&error, "matcher candidate visits");
}
