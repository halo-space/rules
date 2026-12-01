use super::support::*;
use super::*;

#[test]
fn alpha_exists_activates_once_and_suppresses_later_candidates() {
    let facts = vec![
        Fact::new("order", "order-inactive", json!({ "active": false })),
        Fact::new("order", "order-active", json!({ "active": true })),
        Fact::new("order", "order-invalid", json!({ "active": 1 })),
    ];
    assert_differential(ALPHA_EXISTS, facts);

    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("rules should build an index");
    let mut state = State::new(&index, limits).expect("state should initialize");
    state
        .insert(Fact::new(
            "order",
            "order-active",
            json!({ "active": true }),
        ))
        .expect("witness insert should succeed");
    let evaluations = state.evaluation_count();
    state
        .insert(Fact::new("order", "order-invalid", json!({ "active": 1 })))
        .expect("suppressed candidate insert should succeed");
    assert_eq!(state.evaluation_count(), evaluations);
    assert_eq!(
        state
            .snapshot()
            .expect("witness should suppress the invalid candidate")
            .matched
            .len(),
        1
    );
}

#[test]
fn alpha_not_starts_active_and_invalidates_on_witness() {
    assert_differential(NOT, vec![Fact::new("order", "order-1", json!({}))]);
    assert_differential(
        ALPHA_NOT,
        vec![
            Fact::new("order", "order-open", json!({ "blocked": false })),
            Fact::new("order", "order-blocked", json!({ "blocked": true })),
            Fact::new("order", "order-invalid", json!({ "blocked": 1 })),
        ],
    );

    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_NOT, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("rules should build an index");
    let mut state = State::new(&index, limits).expect("state should initialize");
    let initial = state.snapshot().expect("empty not frontier should match");
    assert_eq!(initial.matched.len(), 1);
    assert_eq!(initial.matched[0].bindings.len(), 0);
    state
        .insert(Fact::new(
            "order",
            "order-blocked",
            json!({ "blocked": true }),
        ))
        .expect("witness insert should succeed");
    assert_eq!(
        state
            .snapshot()
            .expect("not witness should invalidate the Hit")
            .matched
            .len(),
        0
    );
}

#[test]
fn join_exists_frontiers_are_prefix_local_and_witnesses_stay_unbound() {
    let facts = vec![
        Fact::new(
            "order",
            "order-u1",
            json!({ "userId": "user-1", "active": true }),
        ),
        Fact::new(
            "order",
            "order-u2-inactive",
            json!({ "userId": "user-2", "active": false }),
        ),
        Fact::new("product", "product-u1", json!({ "userId": "user-1" })),
        Fact::new("product", "product-u2", json!({ "userId": "user-2" })),
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
        Fact::new(
            "order",
            "order-u2",
            json!({ "userId": "user-2", "active": true }),
        ),
        Fact::new(
            "order",
            "order-suppressed",
            json!({ "userId": "user-1", "active": 1 }),
        ),
    ];
    assert_differential(JOIN_EXISTS, facts.clone());

    let limits = Limits::default();
    let plan = compiler::from_json(JOIN_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("rules should build an index");
    let mut state = State::new(&index, limits).expect("state should initialize");
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }
    let snapshot = state.snapshot().expect("joined exists should settle");
    assert_eq!(snapshot.matched.len(), 2);
    assert!(
        snapshot
            .matched
            .iter()
            .all(|matched| matched.bindings.contains_key("user")
                && matched.bindings.contains_key("product")
                && !matched.bindings.contains_key("order"))
    );
}

#[test]
fn join_not_witness_invalidates_only_its_prefix() {
    assert_differential(
        JOIN_NOT,
        vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("user", "user-2", json!({})),
            Fact::new("product", "product-u1", json!({ "userId": "user-1" })),
            Fact::new("product", "product-u2", json!({ "userId": "user-2" })),
            Fact::new(
                "order",
                "order-u1",
                json!({ "userId": "user-1", "blocked": true }),
            ),
            Fact::new(
                "order",
                "order-suppressed",
                json!({ "userId": "user-1", "blocked": 1 }),
            ),
            Fact::new(
                "order",
                "order-u2",
                json!({ "userId": "user-2", "blocked": true }),
            ),
        ],
    );
}

#[test]
fn consecutive_empty_not_frontiers_reach_later_one_pattern() {
    assert_differential(
        CONSECUTIVE_NOT,
        vec![
            Fact::new("product", "product-1", json!({})),
            Fact::new("user", "user-1", json!({ "banned": false })),
            Fact::new("order", "order-1", json!({ "blocked": true })),
        ],
    );
}

#[test]
fn leading_not_cold_load_reaches_later_one_pattern() {
    let limits = Limits::default();
    let plan = compiler::from_json(CONSECUTIVE_NOT, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("rules should build an index");
    let facts = vec![
        Fact::new("user", "user-1", json!({ "banned": false })),
        Fact::new("product", "product-1", json!({})),
    ];
    let state = State::load(&index, limits, facts.clone()).expect("state should initialize");
    let oracle = ScanOracle::new(facts).expect("fixture should be valid");

    assert_eq!(
        state.snapshot(),
        oracle.snapshot(&plan, &limits),
        "leading not should propagate an empty prefix during cold load"
    );
}

#[test]
fn quantified_error_stops_frontier_and_preserves_join_short_circuiting() {
    assert_differential(
        QUANTIFIED_ERROR,
        vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new(
                "order",
                "order-skipped",
                json!({ "userId": "user-2", "enabled": 1 }),
            ),
            Fact::new(
                "order",
                "order-invalid",
                json!({ "userId": "user-1", "enabled": 1 }),
            ),
            Fact::new(
                "order",
                "order-later",
                json!({ "userId": "user-1", "enabled": true }),
            ),
        ],
    );
}

#[test]
fn multi_pattern_and_quantified_paths_are_supported() {
    let limits = Limits::default();
    let multi =
        compiler::from_json(MULTI_PATTERN, &limits).expect("multi-pattern rules should compile");
    let index = Index::compile(&multi).expect("mode-one path should compile");
    let facts = vec![
        Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        Fact::new("user", "user-1", json!({})),
        Fact::new("order", "order-2", json!({ "userId": "user-2" })),
        Fact::new("user", "user-2", json!({})),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&index, limits).expect("state should initialize");
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }
    assert_eq!(
        state.snapshot(),
        oracle.snapshot(&multi, &limits),
        "multi-pattern candidate should match the scan oracle"
    );

    let exists = compiler::from_json(EXISTS, &limits).expect("exists rules should compile");
    let exists_index = Index::compile(&exists).expect("exists path should compile");
    let mut exists_state = State::new(&exists_index, limits).expect("state should initialize");
    let mut exists_oracle = ScanOracle::new(Vec::new()).expect("empty fixture should be valid");
    assert_eq!(
        exists_state.snapshot(),
        exists_oracle.snapshot(&exists, &limits)
    );
    let order = Fact::new("order", "order-1", json!({}));
    exists_state
        .insert(order.clone())
        .expect("exists candidate insert should succeed");
    exists_oracle
        .apply(FactChange::Insert(order))
        .expect("oracle insert should succeed");
    assert_eq!(
        exists_state.snapshot(),
        exists_oracle.snapshot(&exists, &limits)
    );
}
