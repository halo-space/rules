use serde_json::json;

use super::{Row, Stage, budget::Budget, lookup::Index};
use crate::{
    Fact,
    error::Code,
    expression,
    limits::Run,
    model::{
        Mode,
        compiled::{self, Lookup},
    },
    runtime::memory::{FactHandle, Memory},
};

#[test]
fn binding_growth_rejects_usize_overflow() {
    let error = Budget::new(&Run::default())
        .expand(usize::MAX, 2)
        .expect_err("overflowing growth must fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
}

#[test]
fn cumulative_overflow_does_not_reserve_rows() {
    let mut budget = Budget::new(&Run {
        max_total_bindings: usize::MAX,
        ..Run::default()
    });
    budget.bindings = usize::MAX - 1;
    let mut rows = Vec::new();
    let error = budget.reserve(&mut rows, 2).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), "bindings");
    assert_eq!(budget.bindings, usize::MAX - 1);
    assert_eq!(rows.capacity(), 0);
    budget.reserve(&mut rows, 1).expect("exactly at the limit");
    assert_eq!(budget.bindings, usize::MAX);
}

#[test]
fn quantified_modes_preserve_only_the_expected_candidate_state() {
    let memory = Memory::new(vec![Fact::new("order", "order-1", json!({}))]);
    let run = |mode, candidate_handles: &[FactHandle]| {
        let pattern = compiled::Pattern {
            fact_type: "order".to_owned(),
            binding: "order".to_owned(),
            mode,
            condition: None,
        };
        let bindings = [Row::default()];
        let context = Stage {
            pattern: &pattern,
            bindings: &bindings,
            candidates: candidate_handles,
            memory: &memory,
            payloads: &std::collections::HashMap::new(),
            vars: None,
            budget: &expression::Budget::run(&Run::default()),
        };
        let matches = context
            .run(&mut Budget::new(&Run {
                max_bindings: 1,
                ..Run::default()
            }))
            .expect("quantified matching should succeed");
        assert!(matches.iter().all(|b| b.len() == 0));
        matches.len()
    };

    assert_eq!(run(Mode::Exists, &[]), 0);
    assert_eq!(run(Mode::Not, &[]), 1);
    assert_eq!(run(Mode::Exists, memory.candidate_handles("order")), 1);
    assert_eq!(run(Mode::Not, memory.candidate_handles("order")), 0);
}

fn bounds() -> expression::Bounds {
    expression::Budget::run(&Run::default()).values
}

#[test]
fn empty_join_lookup_does_not_probe_bindings() {
    let descriptors = [Lookup {
        current: vec!["userId".to_owned()],
        binding: "missing".to_owned(),
        previous: vec!["id".to_owned()],
    }];
    let mut budget = Budget::new(&Run::default());
    let memory = Memory::new(Vec::new());
    let mut lookup = Index::build(&descriptors, &[], &memory, bounds(), &mut budget)
        .expect("empty lookup construction should stay within budget")
        .expect("valid descriptors should build an empty lookup");

    assert_eq!(lookup.candidates(&Row::default()), Some(&[][..]));
    assert_eq!(budget.visits, 0);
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
    let mut budget = Budget::new(&Run::default());
    let mut lookup = Index::build(&descriptors, order_handles, &memory, bounds(), &mut budget)
        .expect("lookup construction should stay within budget")
        .expect("homogeneous string keys should build a lookup");
    let prefix = Row::default().extend("user")(user_handle);

    assert_eq!(
        lookup.candidates(&prefix),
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
    let mut budget = Budget::new(&Run::default());
    let mut lookup = Index::build(&descriptors, order_handles, &memory, bounds(), &mut budget)
        .expect("lookup construction should stay within budget")
        .expect("homogeneous numeric keys should build a lookup");
    let prefix = Row::default().extend("user")(user_handle);

    assert_eq!(
        lookup.candidates(&prefix),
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
    let mut budget = Budget::new(&Run::default());
    let mut lookup = Index::build(&descriptors, order_handles, &memory, bounds(), &mut budget)
        .expect("lookup construction should stay within budget")
        .expect("homogeneous composite keys should build a lookup");
    let account = Row::default().extend("account")(account_handle);
    let prefix = account.extend("user")(user_handle);

    assert_eq!(
        lookup.candidates(&prefix),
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
    let mut budget = Budget::new(&Run::default());

    assert!(
        Index::build(
            &descriptors,
            memory.candidate_handles("order"),
            &memory,
            bounds(),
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
    let mut budget = Budget::new(&Run::default());

    assert!(
        Index::build(
            &descriptors,
            memory.candidate_handles("order"),
            &memory,
            bounds(),
            &mut budget,
        )
        .expect("lookup construction should stay within budget")
        .is_none()
    );
}
