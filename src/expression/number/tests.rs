use serde_json::json;

use super::{Key, compare};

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
            let evaluator_equal = compare(left, right).expect("fixture numbers should compare")
                == std::cmp::Ordering::Equal;

            assert_eq!(
                Key::new(left) == Key::new(right),
                evaluator_equal,
                "key equality differs from evaluator equality for {left} and {right}"
            );
        }
    }
}

#[test]
fn ordering_matches_the_exact_numeric_sequence() {
    let values = [
        json!(-f64::MAX),
        json!(-1e40),
        json!(-2.0_f64.powi(127)),
        json!(i64::MIN),
        json!(-4_503_599_627_370_495.5),
        json!(-1),
        json!(-0.75),
        json!(-0.5),
        json!(-f64::from_bits(1)),
        json!(0),
        json!(f64::from_bits(1)),
        json!(0.5),
        json!(1),
        json!(4_503_599_627_370_495.5),
        json!(9_007_199_254_740_992.0),
        json!(9_007_199_254_740_993_u64),
        json!(u64::MAX),
        json!(2.0_f64.powi(64)),
        json!(2.0_f64.powi(127)),
        json!(1e40),
        json!(f64::MAX),
    ];
    for (i, a) in values.iter().enumerate() {
        for (j, b) in values.iter().enumerate() {
            let result = compare(a.as_number().unwrap(), b.as_number().unwrap()).unwrap();
            assert_eq!(result, i.cmp(&j), "{a} vs {b}");
        }
    }
}

#[test]
fn integral_floats_use_exact_digits_at_the_signed_boundary() {
    let boundary = 2.0_f64.powi(127);
    assert_eq!(Key::float(-boundary), Key::Integer(i128::MIN));
    assert_eq!(
        Key::float(boundary),
        Key::Wide((1_u128 << 127).to_string().into())
    );
    assert_eq!(
        Key::float(1e40),
        Key::Wide("10000000000000000303786028427003666890752".into())
    );
    assert_eq!(Key::float(-0.0), Key::Integer(0));
}
