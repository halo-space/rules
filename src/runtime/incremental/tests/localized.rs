use super::support::assert_differential;
use super::*;
use crate::runtime::incremental::keys::Frontier as FrontierKey;
use crate::runtime::incremental::layout::PathId;

const TWO_PATHS: &str = r#"
{
  "schemaVersion":"1.0",
  "id":"localized",
  "rules":[
    {
      "id":"active_order",
      "when":[{"type":"order","as":"order","where":"order.active == true"}],
      "then":[]
    },
    {
      "id":"online_device",
      "when":[{
        "type":"device",
        "as":"device",
        "mode":"exists",
        "where":"device.online == true"
      }],
      "then":[]
    }
  ]
}
"#;

const PAYLOAD_AND_VAR_SCOPE: &str = r#"
{
  "schemaVersion":"1.0",
  "id":"scope-parity",
  "payloads":[
    {"name":"base","value":99},
    {"name":"minimum","expression":"base + 1"}
  ],
  "rules":[
    {
      "id":"qualified_order",
      "vars":[
        {"name":"threshold","expression":"order.limit + minimum"}
      ],
      "when":[
        {"type":"order","as":"order","where":"order.amount >= threshold"}
      ],
      "then":[]
    }
  ]
}
"#;

#[test]
fn payload_and_var_scopes_match_scan() {
    assert_differential(
        PAYLOAD_AND_VAR_SCOPE,
        vec![
            Fact::new("order", "order-1", json!({"limit":20,"amount":150})),
            Fact::new("order", "order-2", json!({"limit":20,"amount":110})),
            Fact::new("order", "order-3", json!({"limit":0,"amount":100})),
        ],
    );
}

#[test]
fn bulk_load_matches_scan_and_rejects_invalid_batches() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let facts = vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("order", "order-1", json!({ "userId":"user-1" })),
    ];
    let state = State::load(&index, limits, facts.clone()).expect("batch should load");
    let oracle = ScanOracle::new(facts).expect("oracle should load");
    assert_eq!(state.snapshot(), oracle.snapshot(&plan, &limits));

    let duplicate = State::load(
        &index,
        limits,
        vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("user", "user-1", json!({})),
        ],
    )
    .expect_err("duplicate batch should fail");
    assert_eq!(duplicate.code(), &crate::error::Code::DuplicateFactId);

    let bounded = Limits {
        max_facts: 1,
        ..limits
    };
    let error = State::load(
        &index,
        bounded,
        vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-1", json!({})),
        ],
    )
    .expect_err("one-past batch should fail");
    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
}

#[test]
fn mutation_rebuilds_only_paths_for_the_changed_type() {
    let limits = Limits::default();
    let plan = compiler::from_json(TWO_PATHS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::load(
        &index,
        limits,
        vec![
            Fact::new("order", "order-1", json!({ "active":false })),
            Fact::new("device", "device-1", json!({ "online":true })),
        ],
    )
    .expect("state should load");
    let order = PathId(0);
    let device = PathId(1);
    let before_order = state.rebuild_count(order);
    let before_device = state.rebuild_count(device);
    let before_device_records = state.record_counts(device);
    let before_usage = state.usage_counts();
    assert!(before_device_records.0 > 0);
    assert!(before_device_records.1 > 0);
    assert!(before_device_records.2 > 0);
    assert!(before_device_records.3 > 0);

    state
        .update(Fact::new("order", "order-1", json!({ "active":true })))
        .expect("order update should succeed");

    assert_eq!(state.rebuild_count(order), before_order + 1);
    assert_eq!(state.rebuild_count(device), before_device);
    assert_eq!(state.record_counts(device), before_device_records);
    assert_eq!(state.usage_counts(), before_usage);
    assert_eq!(
        state
            .snapshot()
            .expect("snapshot should settle")
            .matched
            .len(),
        2
    );
}

#[test]
fn path_lookup_buckets_follow_insert_update_and_retract() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::load(
        &index,
        limits,
        vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("user", "user-2", json!({})),
            Fact::new("order", "order-1", json!({ "userId":"user-1" })),
            Fact::new("order", "order-2", json!({ "userId":"user-1" })),
        ],
    )
    .expect("state should load");
    let user_1 = *state
        .identities
        .get(&("user".to_owned(), "user-1".to_owned()))
        .expect("user-1 handle should exist");
    let user_2 = *state
        .identities
        .get(&("user".to_owned(), "user-2".to_owned()))
        .expect("user-2 handle should exist");
    let order_1 = *state
        .identities
        .get(&("order".to_owned(), "order-1".to_owned()))
        .expect("order-1 handle should exist");
    let order_2 = *state
        .identities
        .get(&("order".to_owned(), "order-2".to_owned()))
        .expect("order-2 handle should exist");

    assert_eq!(
        state.lookup_candidates_ref(PathId(0), 1, &[user_1]),
        Some(vec![order_1, order_2])
    );
    state
        .update(Fact::new("order", "order-2", json!({ "userId":"user-2" })))
        .expect("order update should succeed");
    assert_eq!(
        state.lookup_candidates_ref(PathId(0), 1, &[user_1]),
        Some(vec![order_1])
    );
    assert_eq!(
        state.lookup_candidates_ref(PathId(0), 1, &[user_2]),
        Some(vec![order_2])
    );

    state
        .retract("order", "order-1")
        .expect("order retract should succeed");
    assert_eq!(
        state.lookup_candidates_ref(PathId(0), 1, &[user_1]),
        Some(Vec::new())
    );
    state
        .insert(Fact::new("order", "order-3", json!({ "userId":"user-2" })))
        .expect("order insert should succeed");
    let order_3 = *state
        .identities
        .get(&("order".to_owned(), "order-3".to_owned()))
        .expect("order-3 handle should exist");
    assert_eq!(
        state.lookup_candidates_ref(PathId(0), 1, &[user_2]),
        Some(vec![order_2, order_3])
    );
}

#[test]
fn incompatible_lookup_key_disables_the_slot_and_preserves_scan_parity() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let facts = vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("order", "order-1", json!({ "userId":"user-1" })),
    ];
    let mut state = State::load(&index, limits, facts.clone()).expect("state should load");
    let user_1 = *state
        .identities
        .get(&("user".to_owned(), "user-1".to_owned()))
        .expect("user-1 handle should exist");
    assert!(
        state
            .lookup_candidates_ref(PathId(0), 1, &[user_1])
            .is_some()
    );

    state
        .update(Fact::new(
            "order",
            "order-1",
            json!({ "userId": { "nested": "user-1" } }),
        ))
        .expect("incompatible key update should use scan fallback");
    assert!(
        state
            .lookup_candidates_ref(PathId(0), 1, &[user_1])
            .is_none()
    );

    let mut oracle = ScanOracle::new(facts).expect("oracle should load");
    oracle
        .apply(FactChange::Update(Fact::new(
            "order",
            "order-1",
            json!({ "userId": { "nested": "user-1" } }),
        )))
        .expect("oracle update should succeed");
    assert_eq!(state.snapshot(), oracle.snapshot(&plan, &limits));
}

#[test]
fn failed_lookup_update_restores_buckets() {
    let limits = Limits::default();
    let plan = compiler::from_json(MULTI_PATTERN, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::load(
        &index,
        limits,
        vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("user", "user-2", json!({})),
            Fact::new("order", "order-1", json!({ "userId":"user-1" })),
        ],
    )
    .expect("state should load");
    let user_1 = *state
        .identities
        .get(&("user".to_owned(), "user-1".to_owned()))
        .expect("user-1 handle should exist");
    let user_2 = *state
        .identities
        .get(&("user".to_owned(), "user-2".to_owned()))
        .expect("user-2 handle should exist");
    let order_1 = *state
        .identities
        .get(&("order".to_owned(), "order-1".to_owned()))
        .expect("order-1 handle should exist");
    let before = state.snapshot().expect("snapshot should settle");
    state.limits.max_visits = 0;

    let error = state
        .update(Fact::new("order", "order-1", json!({ "userId":"user-2" })))
        .expect_err("update should exceed the visit limit");
    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert_eq!(
        state.lookup_candidates_ref(PathId(0), 1, &[user_1]),
        Some(vec![order_1])
    );
    assert_eq!(
        state.lookup_candidates_ref(PathId(0), 1, &[user_2]),
        Some(Vec::new())
    );

    state.limits = limits;
    assert_eq!(state.snapshot().expect("rollback should settle"), before);
}

#[test]
fn unrelated_fact_does_not_rebuild_any_path() {
    let limits = Limits::default();
    let plan = compiler::from_json(TWO_PATHS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::new(&index, limits).expect("state should initialize");
    let before = [
        state.rebuild_count(PathId(0)),
        state.rebuild_count(PathId(1)),
    ];
    let before_records = [
        state.record_counts(PathId(0)),
        state.record_counts(PathId(1)),
    ];
    let before_usage = state.usage_counts();

    state
        .insert(Fact::new("noise", "noise-1", json!({ "value":1 })))
        .expect("unrelated insert should succeed");
    state
        .update(Fact::new("noise", "noise-1", json!({ "value":2 })))
        .expect("unrelated update should succeed");
    state
        .retract("noise", "noise-1")
        .expect("unrelated retract should succeed");

    assert_eq!(
        [
            state.rebuild_count(PathId(0)),
            state.rebuild_count(PathId(1))
        ],
        before
    );
    assert_eq!(
        [
            state.record_counts(PathId(0)),
            state.record_counts(PathId(1))
        ],
        before_records
    );
    assert_eq!(state.usage_counts(), before_usage);
}

#[test]
fn unrelated_join_frontier_keeps_its_derived_state() {
    let limits = Limits::default();
    let plan = compiler::from_json(JOIN_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::load(
        &index,
        limits,
        vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("user", "user-2", json!({})),
            Fact::new(
                "order",
                "order-1",
                json!({ "userId": "user-1", "active": true }),
            ),
            Fact::new(
                "order",
                "order-2",
                json!({ "userId": "user-2", "active": true }),
            ),
            Fact::new("product", "product-1", json!({ "userId": "user-1" })),
            Fact::new("product", "product-2", json!({ "userId": "user-2" })),
        ],
    )
    .expect("state should load");
    let user_2 = *state
        .identities
        .get(&("user".to_owned(), "user-2".to_owned()))
        .expect("user-2 handle should exist");
    let key = FrontierKey::new(&index.paths[0], 1, &[user_2]);
    let before = state.derived[0]
        .frontiers
        .get(&key)
        .copied()
        .expect("user-2 frontier should exist");

    state
        .update(Fact::new(
            "order",
            "order-1",
            json!({ "userId": "user-1", "active": false }),
        ))
        .expect("unrelated prefix update should succeed");

    assert_eq!(state.derived[0].frontiers.get(&key).copied(), Some(before));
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
fn earlier_quantified_candidate_regains_error_precedence() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let facts = vec![
        Fact::new("order", "order-1", json!({ "active":false })),
        Fact::new("order", "order-2", json!({ "active":true })),
    ];
    let mut state = State::load(&index, limits, facts.clone()).expect("state should load");
    let mut oracle = ScanOracle::new(facts).expect("oracle should load");

    let change = FactChange::Update(Fact::new("order", "order-1", json!({ "active":1 })));
    state
        .update(match &change {
            FactChange::Update(fact) => fact.clone(),
            _ => unreachable!("fixture is an update"),
        })
        .expect("update should store strict evaluation result");
    oracle.apply(change).expect("oracle update should succeed");

    assert_eq!(
        state.snapshot().expect_err("earlier candidate should fail"),
        oracle
            .snapshot(&plan, &limits)
            .expect_err("scan should fail")
    );
}

#[test]
fn retracting_earlier_quantified_candidate_preserves_witness_order() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let facts = vec![
        Fact::new("order", "order-1", json!({ "active":false })),
        Fact::new("order", "order-2", json!({ "active":true })),
    ];
    let mut state = State::load(&index, limits, facts.clone()).expect("state should load");
    let mut oracle = ScanOracle::new(facts).expect("oracle should load");

    let change = FactChange::Retract {
        fact_type: "order".to_owned(),
        id: "order-1".to_owned(),
    };
    state
        .retract("order", "order-1")
        .expect("earlier candidate retract should succeed");
    oracle.apply(change).expect("oracle retract should succeed");

    assert_eq!(state.snapshot(), oracle.snapshot(&plan, &limits));
}

#[test]
fn revision_overflow_preserves_fact_and_path_records() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::load(
        &index,
        limits,
        vec![Fact::new("order", "order-1", json!({ "active":true }))],
    )
    .expect("state should load");
    assert!(state.set_revision("order", "order-1", u64::MAX));
    let before = state.snapshot().expect("snapshot should settle");
    let before_records = state.record_counts(PathId(0));
    let before_usage = state.usage_counts();

    let error = state
        .update(Fact::new("order", "order-1", json!({ "active":false })))
        .expect_err("revision overflow should fail");

    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert_eq!(state.revision("order", "order-1"), Some(u64::MAX));
    assert_eq!(state.record_counts(PathId(0)), before_records);
    assert_eq!(state.usage_counts(), before_usage);
    assert_eq!(
        state.snapshot().expect("state should remain settled"),
        before
    );
}

#[test]
fn propagation_limit_failure_restores_update_exactly() {
    let limits = Limits::default();
    let plan = compiler::from_json(ALPHA_EXISTS, &limits).expect("rules should compile");
    let index = Index::compile(&plan).expect("index should compile");
    let mut state = State::load(
        &index,
        limits,
        vec![Fact::new("order", "order-1", json!({ "active":true }))],
    )
    .expect("state should load");
    let before = state.snapshot().expect("snapshot should settle");
    let revision = state.revision("order", "order-1");
    state.limits.max_visits = 0;

    let error = state
        .update(Fact::new("order", "order-1", json!({ "active":false })))
        .expect_err("propagation should exceed candidate visits");
    assert_eq!(error.code(), &crate::error::Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("has_active_order"));

    state.limits = limits;
    assert_eq!(state.revision("order", "order-1"), revision);
    assert_eq!(state.snapshot().expect("rollback should settle"), before);
}

#[test]
fn guarded_vars_match_scan_across_lookup_and_fallback() {
    for key in ["o.owner", "o.data['owner']"] {
        let rules = json!({"schemaVersion":"1.0","id":"join","rules":[{
            "id":"check","vars":[{"name":"price","expression":"o.amount / o.qty"}],
            "when":[{"type":"user","as":"u"},{"type":"order","as":"o","where":format!("{key} == u.id && (o.qty == 0 || price > 10)")}],
            "then":[]
        }]});
        assert_differential(
            &rules.to_string(),
            vec![
                Fact::new("user", "u1", json!({})),
                Fact::new("order", "skipped", json!({"owner":"other","qty":0})),
                Fact::new("order", "zero", json!({"owner":"u1","qty":0})),
                Fact::new("order", "ok", json!({"owner":"u1","qty":1,"amount":20})),
                Fact::new(
                    "order",
                    "error",
                    json!({"owner":"u1","qty":1,"amount":false}),
                ),
            ],
        );
    }
}
