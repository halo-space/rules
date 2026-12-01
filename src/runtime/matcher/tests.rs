use serde_json::json;

use super::{
    AlphaCache, Bindings, JoinLookup, MatchBudget, PatternContext, Quantifier, expanded_count,
    match_quantified,
};
use crate::{
    ErrorCode,
    model::{
        Cardinality, Fact,
        compiled::{self, Lookup},
    },
    runtime::memory::{FactHandle, Memory},
};

#[test]
fn binding_growth_rejects_usize_overflow() {
    let error =
        expanded_count(usize::MAX, 2, usize::MAX).expect_err("overflowing growth must fail");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
}

#[test]
fn quantified_modes_preserve_only_the_expected_candidate_state() {
    let memory = Memory::new(vec![Fact::new("order", "order-1", json!({}))]);
    let run = |quantifier, candidate_handles: &[FactHandle]| {
        let pattern = compiled::Pattern {
            fact_type: "order".to_owned(),
            binding: "order".to_owned(),
            cardinality: Cardinality::Exists,
            condition: None,
        };
        let bindings = [Bindings::new()];
        let context = PatternContext {
            condition: None,
            bindings: &bindings,
            candidate_handles,
            memory: &memory,
            max_bindings: 1,
            payloads: &std::collections::HashMap::new(),
            vars: &[],
        };
        let mut alpha_cache = AlphaCache::new();
        let mut budget = MatchBudget::new(usize::MAX);

        match_quantified(
            &pattern,
            &context,
            quantifier,
            &mut alpha_cache,
            &mut budget,
        )
        .expect("quantified matching should succeed")
    };

    assert_eq!(run(Quantifier::Exists, &[]).len(), 0);
    assert_eq!(run(Quantifier::Not, &[]), vec![Bindings::new()]);
    assert_eq!(
        run(Quantifier::Exists, memory.candidate_handles("order")),
        vec![Bindings::new()]
    );
    assert_eq!(
        run(Quantifier::Not, memory.candidate_handles("order")).len(),
        0
    );
}

#[test]
fn empty_join_lookup_does_not_probe_bindings() {
    let descriptors = [Lookup {
        current: vec!["userId".to_owned()],
        binding: "missing".to_owned(),
        previous: vec!["id".to_owned()],
    }];
    let mut budget = MatchBudget::new(usize::MAX);
    let memory = Memory::new(Vec::new());
    let lookup = JoinLookup::build(&descriptors, &[], &memory, &mut budget)
        .expect("empty lookup construction should stay within budget")
        .expect("valid descriptors should build an empty lookup");

    assert_eq!(lookup.candidates(&Bindings::new(), &memory), Some(&[][..]));
    assert_eq!(budget.candidate_visits, 0);
}

#[test]
fn join_lookup_preserves_bucket_candidate_order() {
    let memory = Memory::new(vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("order", "order-2", json!({ "userId": "user-1" })),
        Fact::new("order", "order-x", json!({ "userId": "user-2" })),
        Fact::new("order", "order-1", json!({ "userId": "user-1" })),
    ]);
    let descriptors = [Lookup {
        current: vec!["userId".to_owned()],
        binding: "user".to_owned(),
        previous: vec!["id".to_owned()],
    }];
    let user_handle = memory.candidate_handles("user")[0];
    let order_handles = memory.candidate_handles("order");
    let mut budget = MatchBudget::new(usize::MAX);
    let lookup = JoinLookup::build(&descriptors, order_handles, &memory, &mut budget)
        .expect("lookup construction should stay within budget")
        .expect("homogeneous string keys should build a lookup");
    let bindings = Bindings::from([("user".to_owned(), user_handle)]);

    assert_eq!(
        lookup.candidates(&bindings, &memory),
        Some([order_handles[0], order_handles[2]].as_slice())
    );
}

#[test]
fn join_lookup_uses_numeric_equality_keys() {
    let memory = Memory::new(vec![
        Fact::new(
            "user",
            "user-1",
            json!({ "key": 9_223_372_036_854_775_808.0 }),
        ),
        Fact::new(
            "order",
            "order-2",
            json!({ "userKey": 9_223_372_036_854_775_808_u64 }),
        ),
        Fact::new(
            "order",
            "order-x",
            json!({ "userKey": 9_007_199_254_740_993_u64 }),
        ),
        Fact::new(
            "order",
            "order-1",
            json!({ "userKey": 9_223_372_036_854_775_808.0 }),
        ),
    ]);
    let descriptors = [Lookup {
        current: vec!["userKey".to_owned()],
        binding: "user".to_owned(),
        previous: vec!["key".to_owned()],
    }];
    let user_handle = memory.candidate_handles("user")[0];
    let order_handles = memory.candidate_handles("order");
    let mut budget = MatchBudget::new(usize::MAX);
    let lookup = JoinLookup::build(&descriptors, order_handles, &memory, &mut budget)
        .expect("lookup construction should stay within budget")
        .expect("homogeneous numeric keys should build a lookup");
    let bindings = Bindings::from([("user".to_owned(), user_handle)]);

    assert_eq!(
        lookup.candidates(&bindings, &memory),
        Some([order_handles[0], order_handles[2]].as_slice())
    );
}

#[test]
fn join_lookup_combines_components_from_different_bindings() {
    let memory = Memory::new(vec![
        Fact::new("account", "tenant-a", json!({})),
        Fact::new("user", "user-1", json!({ "key": 1.0 })),
        Fact::new(
            "order",
            "order-2",
            json!({ "tenantId": "tenant-a", "userKey": 1 }),
        ),
        Fact::new(
            "order",
            "order-x",
            json!({ "tenantId": "tenant-a", "userKey": 2 }),
        ),
        Fact::new(
            "order",
            "order-1",
            json!({ "tenantId": "tenant-a", "userKey": 1.0 }),
        ),
    ]);
    let descriptors = [
        Lookup {
            current: vec!["tenantId".to_owned()],
            binding: "account".to_owned(),
            previous: vec!["id".to_owned()],
        },
        Lookup {
            current: vec!["userKey".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["key".to_owned()],
        },
    ];
    let account_handle = memory.candidate_handles("account")[0];
    let user_handle = memory.candidate_handles("user")[0];
    let order_handles = memory.candidate_handles("order");
    let mut budget = MatchBudget::new(usize::MAX);
    let lookup = JoinLookup::build(&descriptors, order_handles, &memory, &mut budget)
        .expect("lookup construction should stay within budget")
        .expect("homogeneous composite keys should build a lookup");
    let bindings = Bindings::from([
        ("account".to_owned(), account_handle),
        ("user".to_owned(), user_handle),
    ]);

    assert_eq!(
        lookup.candidates(&bindings, &memory),
        Some([order_handles[0], order_handles[2]].as_slice())
    );
}

#[test]
fn join_lookup_rejects_heterogeneous_composite_component() {
    let memory = Memory::new(vec![
        Fact::new(
            "order",
            "order-1",
            json!({ "tenantId": "tenant-a", "userKey": 1 }),
        ),
        Fact::new(
            "order",
            "order-2",
            json!({ "tenantId": "tenant-a", "userKey": "1" }),
        ),
    ]);
    let descriptors = [
        Lookup {
            current: vec!["tenantId".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["tenant".to_owned()],
        },
        Lookup {
            current: vec!["userKey".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["key".to_owned()],
        },
    ];
    let mut budget = MatchBudget::new(usize::MAX);

    assert!(
        JoinLookup::build(
            &descriptors,
            memory.candidate_handles("order"),
            &memory,
            &mut budget,
        )
        .expect("lookup construction should stay within budget")
        .is_none()
    );
}

#[test]
fn join_lookup_rejects_heterogeneous_candidate_keys() {
    let memory = Memory::new(vec![
        Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        Fact::new("order", "order-2", json!({ "userId": 2 })),
    ]);
    let descriptors = [Lookup {
        current: vec!["userId".to_owned()],
        binding: "user".to_owned(),
        previous: vec!["id".to_owned()],
    }];
    let mut budget = MatchBudget::new(usize::MAX);

    assert!(
        JoinLookup::build(
            &descriptors,
            memory.candidate_handles("order"),
            &memory,
            &mut budget,
        )
        .expect("lookup construction should stay within budget")
        .is_none()
    );
}
