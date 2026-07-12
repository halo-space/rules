use super::support::*;
use super::*;

#[test]
fn insert_snapshots_match_scan_before_and_after_later_facts() {
    let limits = Limits::default();
    let plan = compiler::from_json(SUPPORTED, &limits).expect("supported rules should compile");
    let network = Network::compile(&plan).expect("supported rules should build a network");
    let facts = vec![
        Fact::new("user", "user-1", json!({ "level": "vip" })),
        Fact::new("order", "order-1", json!({ "amount": 120, "active": true })),
        Fact::new("order", "order-2", json!({ "amount": 20, "active": true })),
        Fact::new("user", "user-2", json!({ "level": "standard" })),
    ];
    let mut oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&network, limits).expect("state should initialize");
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }

    assert_eq!(
        state.snapshot(),
        oracle.snapshot(&plan, &limits),
        "initial snapshots should match"
    );

    let evaluations_before = state.evaluation_count();
    let unrelated = Fact::new("product", "product-1", json!({}));
    state
        .insert(unrelated.clone())
        .expect("unrelated insert should succeed");
    oracle
        .apply(FactChange::Insert(unrelated))
        .expect("oracle insert should succeed");
    assert_eq!(state.evaluation_count(), evaluations_before);
    assert_eq!(state.snapshot(), oracle.snapshot(&plan, &limits));

    let later = Fact::new(
        "order",
        "order-3",
        json!({ "amount": 150, "active": false }),
    );
    state
        .insert(later.clone())
        .expect("later insert should succeed");
    oracle
        .apply(FactChange::Insert(later))
        .expect("oracle insert should succeed");

    assert_eq!(
        state.snapshot(),
        oracle.snapshot(&plan, &limits),
        "later insert snapshots should match"
    );
}

#[test]
fn priority_policy_matches_scan() {
    let limits = Limits::default();
    let plan = compiler::from_json(PRIORITY, &limits).expect("priority rules should compile");
    let network = Network::compile(&plan).expect("priority rules should build a network");
    let fact = Fact::new("order", "order-1", json!({ "amount": 120, "active": true }));
    let oracle = ScanOracle::new(vec![fact.clone()]).expect("fixture should be valid");
    let mut state = State::new(&network, limits).expect("state should initialize");
    state.insert(fact).expect("insert should succeed");

    let candidate = state.snapshot().expect("candidate snapshot should succeed");
    let expected = oracle
        .snapshot(&plan, &limits)
        .expect("scan snapshot should succeed");
    assert_eq!(candidate, expected);
    assert_eq!(candidate.matched.len(), 1);
    assert_eq!(candidate.matched[0].rule_id, "large_order");
}

#[test]
fn join_paths_replay_late_earlier_and_later_patterns() {
    assert_differential(
        MULTI_PATTERN,
        vec![
            Fact::new("order", "order-2", json!({ "userId": "user-2" })),
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-3", json!({ "userId": "user-1" })),
            Fact::new("user", "user-2", json!({})),
        ],
    );
}

#[test]
fn mixed_join_and_alpha_predicates_preserve_short_circuiting() {
    let facts = vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new(
            "order",
            "order-skipped",
            json!({ "userId": "user-2", "active": 1 }),
        ),
        Fact::new(
            "order",
            "order-matched",
            json!({ "userId": "user-1", "active": true }),
        ),
    ];
    assert_differential(MIXED_JOIN, facts);

    let limits = Limits::default();
    let plan = compiler::from_json(MIXED_JOIN, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("rules should build a network");
    let mut state = State::new(&network, limits).expect("state should initialize");
    state
        .insert(Fact::new("user", "user-1", json!({})))
        .expect("user insert should succeed");
    state
        .insert(Fact::new(
            "order",
            "order-skipped",
            json!({ "userId": "user-2", "active": 1 }),
        ))
        .expect("false Join should suppress the invalid Alpha predicate");
    assert_eq!(
        state
            .snapshot()
            .expect("short-circuited snapshot should succeed")
            .matched
            .len(),
        0
    );
}

#[test]
fn three_pattern_paths_use_all_previous_bindings() {
    assert_differential(
        THREE_PATTERN,
        vec![
            Fact::new(
                "order",
                "order-1",
                json!({ "tenantId": "tenant-a", "userId": "user-1" }),
            ),
            Fact::new("account", "tenant-a", json!({})),
            Fact::new("user", "user-2", json!({ "tenantId": "tenant-b" })),
            Fact::new(
                "order",
                "order-2",
                json!({ "tenantId": "tenant-a", "userId": "user-2" }),
            ),
            Fact::new("user", "user-1", json!({ "tenantId": "tenant-a" })),
            Fact::new(
                "order",
                "order-3",
                json!({ "tenantId": "tenant-a", "userId": "user-1" }),
            ),
        ],
    );
}

#[test]
fn repeated_fact_types_deduplicate_prefixes_and_hits() {
    let limits = Limits::default();
    let plan = compiler::from_json(REPEATED_TYPE, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("rules should build a network");
    let facts = vec![
        Fact::new("value", "value-b", json!({ "group": "b" })),
        Fact::new("value", "value-a1", json!({ "group": "a" })),
        Fact::new("value", "value-a2", json!({ "group": "a" })),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&network, limits).expect("state should initialize");
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }

    let candidate = state.snapshot().expect("candidate snapshot should succeed");
    let expected = oracle
        .snapshot(&plan, &limits)
        .expect("scan snapshot should succeed");
    assert_eq!(candidate, expected);
    assert_eq!(candidate.matched.len(), 5);
    assert_eq!(
        candidate
            .matched
            .iter()
            .map(|matched| {
                (
                    matched.bindings["left"].id.clone(),
                    matched.bindings["right"].id.clone(),
                )
            })
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        candidate.matched.len(),
        "one ordered tuple must produce one Hit"
    );
}

#[test]
fn alpha_only_later_patterns_keep_scan_expansion_order() {
    assert_differential(
        ALPHA_AFTER_PATTERN,
        vec![
            Fact::new("value", "left-1", json!({ "enabled": false })),
            Fact::new("value", "right-1", json!({ "enabled": true })),
            Fact::new("value", "left-2", json!({ "enabled": false })),
            Fact::new("value", "right-2", json!({ "enabled": true })),
        ],
    );
}

#[test]
fn states_share_topology_but_not_prefix_results() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("rules should build a network");
    let mut first = State::new(&network, limits).expect("state should initialize");
    let mut second = State::new(&network, limits).expect("state should initialize");

    first
        .insert(Fact::new("user", "user-1", json!({})))
        .expect("first state insert should succeed");
    second
        .insert(Fact::new("user", "user-2", json!({})))
        .expect("second state insert should succeed");
    first
        .insert(Fact::new("order", "order-1", json!({ "userId": "user-1" })))
        .expect("first order insert should succeed");

    assert_eq!(
        first
            .snapshot()
            .expect("first snapshot should succeed")
            .matched
            .len(),
        1
    );
    assert!(
        second
            .snapshot()
            .expect("second snapshot should succeed")
            .matched
            .is_empty()
    );
}

#[test]
fn errors_settle_by_rule_and_pattern_order() {
    let limits = Limits::default();
    let plan = compiler::from_json(ORDERED_ERROR, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("rules should build a network");
    let facts = vec![
        Fact::new(
            "order",
            "order-1",
            json!({ "userId": "user-1", "enabled": 1 }),
        ),
        Fact::new("user", "user-1", json!({ "kind": 1 })),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&network, limits).expect("state should initialize");
    for fact in facts {
        state
            .insert(fact)
            .expect("insert should store strict results");
    }

    let candidate = state
        .snapshot()
        .expect_err("candidate should preserve the first rule error");
    let expected = oracle
        .snapshot(&plan, &limits)
        .expect_err("scan should preserve the first rule error");
    assert_eq!(candidate, expected);
    assert_eq!(candidate.rule_id(), Some("first_rule"));
}
