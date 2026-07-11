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
    let mut state = State::new(&network, limits);
    for fact in facts {
        state.insert(fact).expect("insert should succeed");
    }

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
    let mut state = State::new(&network, limits);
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
    assert_differential_with_limits(
        input,
        vec![
            Fact::new("order", "order-1", json!({ "active": true })),
            Fact::new("user", "user-1", json!({})),
            Fact::new("user", "user-2", json!({})),
        ],
        limits,
    );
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
    let mut state = State::new(&network, limits);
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
