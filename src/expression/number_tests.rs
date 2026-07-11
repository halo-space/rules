use serde_json::json;

use super::number::{compare_numbers, number_key};
#[test]
fn number_keys_match_evaluator_equality_classes() {
    let values = [
        json!(i64::MIN),
        json!(-9_223_372_036_854_775_808.0),
        json!(-18_446_744_073_709_551_616.0),
        json!(-0.5),
        json!(-0.0),
        json!(0),
        json!(0.0),
        json!(1),
        json!(1.0),
        json!(1.5),
        json!(9_007_199_254_740_992_u64),
        json!(9_007_199_254_740_992.0),
        json!(9_007_199_254_740_993_u64),
        json!(9_223_372_036_854_775_808_u64),
        json!(9_223_372_036_854_775_808.0),
        json!(u64::MAX),
        json!(18_446_744_073_709_551_616.0),
        json!(1.0e30),
    ];

    for left in &values {
        for right in &values {
            let left = left.as_number().expect("fixture should be a number");
            let right = right.as_number().expect("fixture should be a number");
            let evaluator_equal = compare_numbers(left, right)
                .expect("fixture numbers should compare")
                == std::cmp::Ordering::Equal;

            assert_eq!(
                number_key(left) == number_key(right),
                evaluator_equal,
                "key equality differs from evaluator equality for {left} and {right}"
            );
        }
    }
}
