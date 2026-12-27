use rules::{Fact, Limits};
use serde_json::json;

use super::{INDEX, SCAN, build, engine, failure, limit, order, user};

#[test]
fn mismatched_keys_still_check_both_operands() {
    for (id, owner) in [
        ("abc", "xxxxx"),
        ("xxxxx", "abc"),
        ("a", "界a"),
        ("a", "a\nb"),
    ] {
        let facts = [user(id, 1), order("b", owner, 1)];
        limit(&failure(INDEX, SCAN, 5, &facts), "value bytes");
        limit(
            &failure("a.id == b.owner", "a.id == b.data['owner']", 5, &facts),
            "value bytes",
        );
    }
}

#[test]
fn identity_and_data_use_their_encoded_sizes() {
    for (indexed, scan, a, b) in [
        ("b.type == a.id", "b['type'] == a.id", json!({}), json!({})),
        ("a.type == b.id", "a['type'] == b.id", json!({}), json!({})),
        (
            "b.key == a.key",
            "b['key'] == a.key",
            json!(0),
            json!(100_000),
        ),
        (
            "a.key == b.key",
            "a['key'] == b.key",
            json!(1.234_567),
            json!(0),
        ),
    ] {
        let facts = [
            Fact::new("user", "a", json!({"key":a})),
            Fact::new("order", "b", json!({"key":b})),
        ];
        limit(&failure(indexed, scan, 5, &facts), "value bytes");
    }
    for key in ["界", "a\n", "a\"", "a\\"] {
        let facts = vec![user(key, 1), order("b", key, 1)];
        let decision = engine(INDEX, 5, 3)
            .execute(facts)
            .expect("encoded key fits");
        assert_eq!(decision.matched.len(), 1);
        assert_eq!(decision.stats.visits, 3);
    }
}

#[test]
fn false_requires_five_bytes_even_for_small_numbers() {
    let indexed = "b.group == a.group";
    let facts = [user("a", 1), order("b", "a", 2)];
    let error = failure(indexed, "b['group'] == a.group", 4, &facts);
    limit(&error, "value bytes");
    assert!(error.message().contains("attempted 5"));
    let matched = engine(indexed, 4, 2)
        .execute(vec![user("a", 1), order("b", "a", 1)])
        .expect("true fits");
    assert_eq!(matched.matched.len(), 1);
    assert_eq!(matched.stats.visits, 2);
    let missed = engine(indexed, 5, 2)
        .execute(facts.to_vec())
        .expect("false fits");
    assert_eq!(missed.matched.len(), 0);
}

#[test]
fn no_candidate_does_not_read_the_previous_key() {
    for bytes in [0, 5] {
        let decision = engine(INDEX, bytes, 1)
            .execute(user("too-long", 1))
            .expect("no comparisons");
        assert_eq!(decision.matched.len(), 0);
        assert_eq!(decision.stats.visits, 1);
    }
}

#[test]
fn nested_paths_check_the_leaf_only() {
    let mut limits = Limits::default();
    limits.run.max_value_depth = 0;
    limits.run.max_value_bytes = 5;
    let index = build("b.data.info.owner == a.id", &limits);
    let scan = build("b.data.info['owner'] == a.id", &limits);
    for leaf in [json!("abc"), json!("abcd"), json!([]), json!({})] {
        let facts = vec![
            user("abc", 1),
            Fact::new("order", "b", json!({"info":{"owner":leaf}})),
        ];
        let result = index
            .execute(facts.clone())
            .map(|decision| decision.matched);
        assert_eq!(result, scan.execute(facts).map(|decision| decision.matched));
        match leaf.as_str() {
            Some("abc") => assert_eq!(result.expect("scalar at depth zero").len(), 1),
            Some(_) => limit(&result.unwrap_err(), "value bytes"),
            None => limit(&result.unwrap_err(), "value depth"),
        }
    }
}

#[test]
fn indexed_and_ordered_paths_agree_across_value_budgets() {
    let values = [
        json!(null),
        json!(false),
        json!(true),
        json!(0),
        json!(1.25),
        json!(1000),
        json!(1000.0),
        json!(u64::MAX),
        json!(""),
        json!("a\n"),
        json!("界"),
        json!(["x"]),
        json!({"x": 1}),
    ];
    for bytes in [0, 1, 2, 3, 4, 5, 6, 7, 19, 20] {
        let indexed = engine("b.key == a.key", bytes, 100);
        let scan = engine("b.data['key'] == a.key", bytes, 100);
        for left in &values {
            for right in &values {
                let facts = vec![
                    Fact::new("user", "a", json!({"key":right})),
                    Fact::new("order", "b", json!({"key":left})),
                ];
                assert_eq!(
                    indexed.execute(facts.clone()).map(|d| d.matched),
                    scan.execute(facts).map(|d| d.matched),
                    "bytes={bytes}, left={left}, right={right}"
                );
            }
        }
    }
}
