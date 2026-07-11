use serde_json::{Value, json};

use super::equality::equal_values;
#[test]
fn deeply_nested_composite_equality_uses_an_explicit_stack() {
    let mut left = Value::Null;
    let mut right = Value::Null;
    for _ in 0..10_000 {
        left = Value::Array(vec![left]);
        right = Value::Array(vec![right]);
    }

    assert!(equal_values(&left, &right).expect("deep equality should evaluate"));

    // serde_json::Value itself drops recursively; leaking here keeps this
    // test focused on evaluator stack usage.
    std::mem::forget(left);
    std::mem::forget(right);
}

#[test]
fn iterative_equality_preserves_left_to_right_short_circuiting() {
    let left = json!([1, 2]);
    let right = json!([0, "2"]);

    assert!(!equal_values(&left, &right).expect("first mismatch should short-circuit"));
}
