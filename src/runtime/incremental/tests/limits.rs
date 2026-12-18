use super::super::budget::Bounds;
use super::support::*;
use super::*;

#[test]
fn path_local_join_lookup_avoids_unrelated_candidate_visits() {
    let limits = Limits {
        max_visits: 4,
        ..Limits::default()
    };
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("rules should build an index");
    let facts = vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
        Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        Fact::new("order", "order-2", json!({ "userId": "user-2" })),
        Fact::new("order", "order-3", json!({ "userId": "user-3" })),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::load(&index, Limits::default(), facts)
        .expect("state should initialize before snapshot budget is lowered");
    state.limits = limits;

    let candidate = state
        .snapshot()
        .expect("path-local lookup should stay within the visit limit");
    let expected = oracle
        .snapshot(&plan, &limits)
        .expect_err("scan visits should exceed the limit");
    assert!(expected.message().contains("attempted 5"));
    assert_eq!(candidate.matched.len(), 2);
}

#[test]
fn cartesian_prefix_limit_matches_scan_boundary() {
    let input = r#"
        {
          "schemaVersion": "1.0",
          "id": "cartesian_rules",
          "rules": [{
            "id": "cartesian_rule",
            "when": [
              { "type": "value", "as": "left" },
              { "type": "value", "as": "right" }
            ],
            "then": []
          }]
        }
        "#;
    let limits = Limits {
        max_bindings: 4,
        ..Limits::default()
    };
    let plan = compiler::from_json(input, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("rules should build an index");
    let facts = vec![
        Fact::new("value", "value-1", json!({})),
        Fact::new("value", "value-2", json!({})),
        Fact::new("value", "value-3", json!({})),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&index, limits).expect("state should initialize");
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }

    assert_eq!(
        state
            .snapshot()
            .expect_err("candidate bindings should exceed the limit"),
        oracle
            .snapshot(&plan, &limits)
            .expect_err("scan bindings should exceed the limit")
    );
}

#[test]
fn alpha_quantified_candidates_are_accounted_once_across_prefixes() {
    let input = r#"
        {
          "schemaVersion": "1.0",
          "id": "shared_alpha_exists_rules",
          "rules": [{
            "id": "users_with_active_order",
            "when": [
              { "type": "user", "as": "user" },
              {
                "type": "order",
                "as": "order",
                "mode": "exists",
                "where": "order.active == true"
              }
            ],
            "then": []
          }]
        }
        "#;
    let limits = Limits {
        max_visits: 3,
        max_bindings: 2,
        ..Limits::default()
    };
    let facts = vec![
        Fact::new("order", "order-1", json!({ "active": true })),
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
    ];
    let plan = compiler::from_json(input, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("rules should build an index");
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::load(&index, Limits::default(), facts)
        .expect("state should load before snapshot budget is lowered");
    state.limits = limits;
    assert_eq!(state.snapshot(), oracle.snapshot(&plan, &limits));
}

#[test]
fn quantified_witness_short_circuits_candidate_visit_budget() {
    let limits = Limits {
        max_visits: 1,
        ..Limits::default()
    };
    assert_differential_with_limits(
        ALPHA_EXISTS,
        vec![
            Fact::new("order", "order-active", json!({ "active": true })),
            Fact::new("order", "order-invalid", json!({ "active": 1 })),
        ],
        limits,
    );
}

#[test]
fn binding_limit_error_matches_scan() {
    let limits = Limits {
        max_bindings: 1,
        ..Limits::default()
    };
    let plan = compiler::from_json(LIMIT, &limits).expect("limit rules should compile");
    let index = Index::compile(&plan).expect("limit rules should build an index");
    let facts = vec![
        Fact::new("order", "order-1", json!({})),
        Fact::new("order", "order-2", json!({})),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&index, limits).expect("state should initialize");
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }

    let error = state.snapshot().expect_err("candidate should exceed limit");
    assert_eq!(error.path(), Some("rules[0].when[0]"));
    assert_eq!(
        error,
        oracle
            .snapshot(&plan, &limits)
            .expect_err("scan should exceed limit")
    );
}

#[test]
fn frontier_limit_is_enforced_during_state_construction() {
    let limits = Limits::default();
    let bounds = Bounds {
        frontiers: 0,
        ..Bounds::default()
    };
    let plan = compiler::from_json(ALPHA_NOT, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");

    let error =
        State::bounded(&index, limits, Vec::new(), bounds).expect_err("frontier limit should fail");
    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert!(error.message().contains("frontiers"));
}

#[test]
fn evaluation_limit_failure_rolls_back_insert() {
    let limits = Limits::default();
    let bounds = Bounds {
        evaluations: 0,
        ..Bounds::default()
    };
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state =
        State::bounded(&index, limits, Vec::new(), bounds).expect("state should initialize");
    let before = state.snapshot().expect("initial snapshot should settle");

    let error = state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect_err("evaluation limit should fail");

    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert!(error.message().contains("evaluations"));
    assert_eq!(state.snapshot().expect("snapshot should settle"), before);
    assert_eq!(state.revision("order", "order-1"), None);
}

#[test]
fn dependency_limit_accepts_boundary_and_rejects_one_past() {
    let limits = Limits::default();
    let exact = Bounds {
        dependencies: 2,
        ..Bounds::default()
    };
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state =
        State::bounded(&index, limits, Vec::new(), exact).expect("state should initialize");
    state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect("exact dependency boundary should succeed");

    let strict = Bounds {
        dependencies: 1,
        ..exact
    };
    let mut strict_state =
        State::bounded(&index, limits, Vec::new(), strict).expect("state should initialize");
    let before = strict_state
        .snapshot()
        .expect("initial snapshot should settle");
    let error = strict_state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect_err("one-past dependency boundary should fail");

    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert!(error.message().contains("dependencies"));
    assert_eq!(
        strict_state.snapshot().expect("snapshot should settle"),
        before
    );
}

#[test]
fn failed_update_and_retract_restore_fact_and_revision() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::new(&index, limits).expect("state should initialize");
    state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect("insert should succeed");
    let before = state.snapshot().expect("snapshot should settle");

    state.bounds.evaluations = 0;
    let update = state
        .update(Fact::new("order", "order-1", json!({ "active": false })))
        .expect_err("update should exceed evaluation limit");
    assert_eq!(update.code(), &crate::error::Code::ResourceLimitExceeded);
    assert_eq!(state.revision("order", "order-1"), Some(0));
    assert_eq!(state.snapshot().expect("snapshot should settle"), before);

    state.bounds.evaluations = Bounds::default().evaluations;
    state.bounds.frontiers = 0;
    let retract = state
        .retract("order", "order-1")
        .expect_err("retract should exceed frontier limit");
    assert_eq!(retract.code(), &crate::error::Code::ResourceLimitExceeded);
    assert_eq!(state.revision("order", "order-1"), Some(0));
    assert_eq!(state.snapshot().expect("snapshot should settle"), before);
}

#[test]
fn fact_bytes_limit_applies_before_incremental_mutation() {
    let limits = Limits {
        max_fact_bytes: 16,
        ..Limits::default()
    };
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::new(&index, limits).expect("state should initialize");

    let oversized = Fact::new(
        "order",
        "order-1",
        json!({"active": true, "padding": "01234567890123456789"}),
    );
    let error = state
        .insert(oversized)
        .expect_err("oversized insert should fail before mutation");
    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert_eq!(
        state
            .snapshot()
            .expect("empty state should remain valid")
            .matched
            .len(),
        0
    );

    state
        .insert(Fact::new("order", "order-1", json!({"active": true})))
        .expect("bounded fact should insert");
    let before = state.snapshot().expect("snapshot should settle");
    let error = state
        .update(Fact::new(
            "order",
            "order-1",
            json!({"active": false, "padding": "01234567890123456789"}),
        ))
        .expect_err("oversized update should fail before mutation");
    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert_eq!(
        state.snapshot().expect("previous fact should remain"),
        before
    );
}

#[test]
fn value_bounds_match_scan_for_local_and_join_predicates() {
    let limits = Limits {
        max_value_bytes: 5,
        ..Limits::default()
    };
    assert_differential_with_limits(
        SUPPORTED,
        vec![Fact::new("user", "u", json!({"level":"standard"}))],
        limits,
    );
    assert_differential_with_limits(
        MULTI_PATTERN,
        vec![
            Fact::new("user", "long-id", json!({})),
            Fact::new("order", "o", json!({"userId":"long-id"})),
        ],
        limits,
    );
}
