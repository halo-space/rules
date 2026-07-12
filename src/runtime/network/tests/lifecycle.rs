use super::support::*;
use super::*;

#[test]
fn update_replaces_join_derivations_without_changing_order() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let initial = vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
        Fact::new("order", "order-1", json!({ "userId": "user-1" })),
    ];
    let mut state = State::new(&network, limits).expect("state should initialize");
    let mut oracle = ScanOracle::new(Vec::new()).expect("oracle should initialize");
    for fact in initial {
        apply_change(
            &mut state,
            &mut oracle,
            &plan,
            &limits,
            FactChange::Insert(fact),
        );
    }

    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Update(Fact::new("order", "order-1", json!({ "userId": "user-2" }))),
    );
    assert_eq!(state.revision("order", "order-1"), Some(1));

    let snapshot = state.snapshot().expect("snapshot should settle");
    assert_eq!(snapshot.matched.len(), 1);
    assert_eq!(snapshot.matched[0].bindings["user"].id, "user-2");
}

#[test]
fn retract_removes_only_dependent_join() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let facts = vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
        Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        Fact::new("order", "order-2", json!({ "userId": "user-2" })),
    ];
    let mut state = State::new(&network, limits).expect("state should initialize");
    let mut oracle = ScanOracle::new(Vec::new()).expect("oracle should initialize");
    for fact in facts {
        apply_change(
            &mut state,
            &mut oracle,
            &plan,
            &limits,
            FactChange::Insert(fact),
        );
    }

    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Retract {
            fact_type: "order".to_owned(),
            id: "order-1".to_owned(),
        },
    );

    let snapshot = state.snapshot().expect("snapshot should settle");
    assert_eq!(snapshot.matched.len(), 1);
    assert_eq!(snapshot.matched[0].bindings["order"].id, "order-2");
}

#[test]
fn exists_witness_rewinds_after_retract_and_update() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, limits).expect("state should initialize");
    let mut oracle = ScanOracle::new(Vec::new()).expect("oracle should initialize");

    for id in ["order-1", "order-2"] {
        apply_change(
            &mut state,
            &mut oracle,
            &plan,
            &limits,
            FactChange::Insert(Fact::new("order", id, json!({ "active": true }))),
        );
    }
    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Retract {
            fact_type: "order".to_owned(),
            id: "order-1".to_owned(),
        },
    );
    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Update(Fact::new("order", "order-2", json!({ "active": false }))),
    );
    assert!(
        state
            .snapshot()
            .expect("snapshot should settle")
            .matched
            .is_empty()
    );
}

#[test]
fn not_frontier_reactivates_after_witness_retract() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_NOT, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, limits).expect("state should initialize");
    let mut oracle = ScanOracle::new(Vec::new()).expect("oracle should initialize");

    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Insert(Fact::new(
            "order",
            "order-blocked",
            json!({ "blocked": true }),
        )),
    );
    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Retract {
            fact_type: "order".to_owned(),
            id: "order-blocked".to_owned(),
        },
    );
    assert_eq!(
        state
            .snapshot()
            .expect("snapshot should settle")
            .matched
            .len(),
        1
    );
}

#[test]
fn missing_lifecycle_target_preserves_state() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, limits).expect("state should initialize");
    state
        .insert(Fact::new("order", "order-1", json!({ "active": true })))
        .expect("insert should succeed");
    let before = state.snapshot().expect("snapshot should settle");

    assert!(
        state
            .update(Fact::new("order", "missing", json!({ "active": false })))
            .is_err()
    );
    assert!(state.retract("order", "missing").is_err());
    assert!(
        state
            .insert(Fact::new("order", "order-1", json!({ "active": false })))
            .is_err()
    );
    assert_eq!(state.snapshot().expect("snapshot should settle"), before);
}

#[test]
fn update_recomputes_strict_errors_in_candidate_order() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, limits).expect("state should initialize");
    let mut oracle = ScanOracle::new(Vec::new()).expect("oracle should initialize");

    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Insert(Fact::new("order", "order-1", json!({ "active": 1 }))),
    );
    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Update(Fact::new("order", "order-1", json!({ "active": false }))),
    );
    apply_change(
        &mut state,
        &mut oracle,
        &plan,
        &limits,
        FactChange::Update(Fact::new("order", "order-1", json!({ "active": true }))),
    );

    assert_eq!(
        state
            .snapshot()
            .expect("snapshot should settle")
            .matched
            .len(),
        1
    );
}

#[test]
fn seeded_lifecycle_sequence_matches_scan_after_every_change() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let network = Network::compile(&plan).expect("network should compile");
    let mut state = State::new(&network, limits).expect("state should initialize");
    let mut oracle = ScanOracle::new(Vec::new()).expect("oracle should initialize");

    for id in ["user-1", "user-2"] {
        apply_change(
            &mut state,
            &mut oracle,
            &plan,
            &limits,
            FactChange::Insert(Fact::new("user", id, json!({}))),
        );
    }

    let mut seed = 0x4d59_5df4_d0f3_3173_u64;
    let mut live = [false; 4];
    let mut targets = [0_u8; 4];
    for _ in 0..128 {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let slot = usize::try_from(seed % 4).expect("slot should fit usize");
        let id = format!("order-{slot}");
        let change = if live[slot] {
            if (seed >> 8).is_multiple_of(3) {
                live[slot] = false;
                FactChange::Retract {
                    fact_type: "order".to_owned(),
                    id,
                }
            } else {
                targets[slot] ^= 1;
                FactChange::Update(Fact::new(
                    "order",
                    id,
                    json!({ "userId": format!("user-{}", targets[slot] + 1) }),
                ))
            }
        } else {
            live[slot] = true;
            targets[slot] = u8::try_from((seed >> 16) % 2).expect("target should fit u8");
            FactChange::Insert(Fact::new(
                "order",
                id,
                json!({ "userId": format!("user-{}", targets[slot] + 1) }),
            ))
        };
        apply_change(&mut state, &mut oracle, &plan, &limits, change);
    }
}
