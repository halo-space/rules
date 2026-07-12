use super::support::*;
use super::*;

#[test]
fn join_candidate_visit_limit_matches_scan_boundary() {
    let limits = Limits {
        max_candidate_visits: 4,
        ..Limits::default()
    };
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("rules should build a network");
    let facts = vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
        Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        Fact::new("order", "order-2", json!({ "userId": "user-2" })),
        Fact::new("order", "order-3", json!({ "userId": "user-3" })),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::load(&network, Limits::default(), facts)
        .expect("state should initialize before snapshot budget is lowered");
    state.limits = limits;

    let candidate = state
        .snapshot()
        .expect_err("candidate visits should exceed the limit");
    let expected = oracle
        .snapshot(&plan, &limits)
        .expect_err("scan visits should exceed the limit");
    assert_eq!(candidate, expected);
    assert!(candidate.message().contains("attempted 5"));
}

#[test]
fn cartesian_prefix_limit_matches_scan_boundary() {
    let input = r#"
        {
          "schemaVersion": "1.0",
          "id": "cartesian_network_rules",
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
    let network = Network::compile(&plan).expect("rules should build a network");
    let facts = vec![
        Fact::new("value", "value-1", json!({})),
        Fact::new("value", "value-2", json!({})),
        Fact::new("value", "value-3", json!({})),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&network, limits).expect("state should initialize");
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
                "cardinality": "exists",
                "where": "order.active == true"
              }
            ],
            "then": []
          }]
        }
        "#;
    let limits = Limits {
        max_candidate_visits: 3,
        max_bindings: 2,
        ..Limits::default()
    };
    let facts = vec![
        Fact::new("order", "order-1", json!({ "active": true })),
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
    ];
    let plan = compiler::from_json(input, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("rules should build a network");
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::load(&network, Limits::default(), facts)
        .expect("state should load before snapshot budget is lowered");
    state.limits = limits;
    assert_eq!(state.snapshot(), oracle.snapshot(&plan, &limits));
}

#[test]
fn quantified_witness_short_circuits_candidate_visit_budget() {
    let limits = Limits {
        max_candidate_visits: 1,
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
    let network = Network::compile(&plan).expect("limit rules should build a network");
    let facts = vec![
        Fact::new("order", "order-1", json!({})),
        Fact::new("order", "order-2", json!({})),
    ];
    let oracle = ScanOracle::new(facts.clone()).expect("fixture should be valid");
    let mut state = State::new(&network, limits).expect("state should initialize");
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }

    assert_eq!(
        state.snapshot().expect_err("candidate should exceed limit"),
        oracle
            .snapshot(&plan, &limits)
            .expect_err("scan should exceed limit")
    );
}

#[test]
fn frontier_limit_is_enforced_during_state_construction() {
    let limits = Limits {
        max_network_frontiers: 0,
        ..Limits::default()
    };
    let plan = compiler::from_json(ALPHA_NOT, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");

    let error = State::new(&network, limits).expect_err("frontier limit should fail");
    assert_eq!(error.code(), &crate::ErrorCode::ResourceLimitExceeded);
    assert!(error.message().contains("network frontiers"));
}

#[test]
fn evaluation_limit_failure_rolls_back_insert() {
    let limits = Limits {
        max_network_evaluations: 0,
        ..Limits::default()
    };
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, limits).expect("state should initialize");
    let before = state.snapshot().expect("initial snapshot should settle");

    let error = state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect_err("evaluation limit should fail");

    assert_eq!(error.code(), &crate::ErrorCode::ResourceLimitExceeded);
    assert!(error.message().contains("network evaluations"));
    assert_eq!(state.snapshot().expect("snapshot should settle"), before);
    assert_eq!(state.revision("order", "order-1"), None);
}

#[test]
fn dependency_limit_accepts_boundary_and_rejects_one_past() {
    let exact = Limits {
        max_network_dependencies: 2,
        ..Limits::default()
    };
    let plan = compiler::from_json(ALPHA_EXISTS, &exact).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, exact).expect("state should initialize");
    state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect("exact dependency boundary should succeed");

    let strict = Limits {
        max_network_dependencies: 1,
        ..Limits::default()
    };
    let strict_plan = compiler::from_json(ALPHA_EXISTS, &strict).expect("rules should compile");
    let strict_network = Network::compile(&strict_plan).expect("network should compile");
    let mut strict_state = State::new(&strict_network, strict).expect("state should initialize");
    let before = strict_state
        .snapshot()
        .expect("initial snapshot should settle");
    let error = strict_state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect_err("one-past dependency boundary should fail");

    assert_eq!(error.code(), &crate::ErrorCode::ResourceLimitExceeded);
    assert!(error.message().contains("network dependencies"));
    assert_eq!(
        strict_state.snapshot().expect("snapshot should settle"),
        before
    );
}

#[test]
fn failed_update_and_retract_restore_fact_and_revision() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, limits).expect("state should initialize");
    state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect("insert should succeed");
    let before = state.snapshot().expect("snapshot should settle");

    state.limits.max_network_evaluations = 0;
    let update = state
        .update(Fact::new("order", "order-1", json!({ "active": false })))
        .expect_err("update should exceed evaluation limit");
    assert_eq!(update.code(), &crate::ErrorCode::ResourceLimitExceeded);
    assert_eq!(state.revision("order", "order-1"), Some(0));
    assert_eq!(state.snapshot().expect("snapshot should settle"), before);

    state.limits.max_network_evaluations = Limits::default().max_network_evaluations;
    state.limits.max_network_frontiers = 0;
    let retract = state
        .retract("order", "order-1")
        .expect_err("retract should exceed frontier limit");
    assert_eq!(retract.code(), &crate::ErrorCode::ResourceLimitExceeded);
    assert_eq!(state.revision("order", "order-1"), Some(0));
    assert_eq!(state.snapshot().expect("snapshot should settle"), before);
}
