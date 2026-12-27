use serde_json::{Value, json};

use super::operand::Operand;
use super::{Budget, Functions, Scope, equality, evaluate, parser};
use crate::{
    Error,
    error::Code,
    limits::{Compile, Run},
};

fn equal(left: &Value, right: &Value) -> Result<bool, Error> {
    equality::equal(&Operand::Input(left), &Operand::Input(right))
}

#[test]
fn deeply_nested_composite_equality_uses_an_explicit_stack() {
    let mut left = Value::Null;
    let mut right = Value::Null;
    for _ in 0..10_000 {
        left = Value::Array(vec![left]);
        right = Value::Array(vec![right]);
    }

    assert!(equal(&left, &right).expect("deep equality should evaluate"));

    crate::json::depth::discard([left, right]);
}

#[test]
fn iterative_equality_preserves_left_to_right_short_circuiting() {
    let left = json!([1, 2]);
    let right = json!([0, "2"]);

    assert!(!equal(&left, &right).expect("first mismatch should short-circuit"));
}

#[test]
fn objects_follow_keys_even_when_insertion_order_differs() {
    let left = json!({"a":[{}, [], 1], "b":true});
    let right = json!({"b":true, "a":[{}, [], 1.0]});
    assert!(equal(&left, &right).expect("each key has a comparable value"));
}

#[test]
fn shape_mismatches_precede_incompatible_children() {
    for (left, right) in [
        (json!([1]), json!([true, 2])),
        (json!({"a":1, "b":2}), json!({"a":false, "c":2})),
    ] {
        assert!(!equal(&left, &right).expect("shape mismatch stops traversal"));
    }
}

#[test]
fn nested_objects_resume_the_parent_in_key_order() {
    let left = json!({"z":null, "m":true, "a":{"z":1, "a":2}});
    let different = json!({"z":1, "m":false, "a":{"z":1.0, "a":2}});
    assert!(!equal(&left, &different).expect("m differs before z"));

    let invalid = json!({"z":1, "m":false, "a":{"z":false, "a":2}});
    let error = equal(&left, &invalid).expect_err("a.z precedes m and z");
    assert_eq!(
        error.message(),
        "cannot compare number and boolean for equality"
    );

    let missing = json!({"z":1, "m":false, "a":{"y":1, "a":null}});
    assert!(!equal(&left, &missing).expect("nested key set differs before a.a"));
}

#[test]
fn fields_use_decoded_string_order() {
    let left = json!({"2":0, "10":1});
    let right = json!({"2":false, "10":0});
    assert!(!equal(&left, &right).expect("10 comes before 2 in string order"));

    let escaped: Value = serde_json::from_str(r#"{"z":0,"\u0061":1}"#).unwrap();
    let plain = json!({"z":false, "a":2});
    assert!(!equal(&escaped, &plain).expect("escaped a comes before z"));
}

const SEARCHES: [&str; 3] = ["x in items", "x not in items", "list.contains(items, x)"];

fn search(source: &str, needle: Value, items: Value) -> Result<Value, Error> {
    let expr = parser::parse(source, &Compile::default(), &Functions::default())?;
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert("x".into(), needle);
    scope.insert("items".into(), items);
    evaluate(&expr, &scope)
}

#[test]
fn membership_discards_pending_siblings_and_stops_at_first_match() {
    for (source, expected) in SEARCHES.into_iter().zip([true, false, true]) {
        let needle = json!({"a":[1, 2], "b":0});
        let items = json!([
            {"a":[0, "unreached"], "b":true},
            {"a":[1.0, 2], "b":0},
            null
        ]);
        assert_eq!(
            search(source, needle, items).expect("second element matches"),
            expected,
            "{source}"
        );
    }
}

#[test]
fn nested_searches_reset_pending_fields_between_candidates() {
    let key = json!({"z":true, "a":{"z":1, "a":2}});
    let miss = json!({"z":"skip", "a":{"z":"skip", "a":0}});
    let hit = json!({"z":true, "a":{"z":1.0, "a":2}});
    let invalid = json!({"z":false, "a":{"z":0, "a":null}});
    for (expr, expected) in [
        ("x in items", true),
        ("x not in items", false),
        ("list.contains(items, x)", true),
        ("x in [items[0], items[1], items[2]]", true),
        ("x not in [items[0], items[1], items[2]]", false),
        ("list.contains([items[0], items[1], items[2]], x)", true),
    ] {
        let matched = search(expr, key.clone(), json!([miss, hit, invalid]));
        assert_eq!(matched.expect("second member matches"), expected, "{expr}");
        let error = search(expr, key.clone(), json!([miss, invalid, hit]))
            .expect_err("invalid member precedes hit");
        assert_eq!(
            error.message(),
            "cannot compare null and number for equality"
        );
    }
}

#[test]
fn membership_uses_exact_numbers_and_handles_empty_lists() {
    for (source, expected) in SEARCHES.into_iter().zip([false, true, false]) {
        for items in [json!([]), json!([9_007_199_254_740_992.0])] {
            let key = json!(9_007_199_254_740_993_u64);
            assert_eq!(
                search(source, key, items).expect("no exact match"),
                expected,
                "{source}"
            );
        }
    }
}

#[test]
fn membership_reports_the_first_reached_type_error() {
    for source in SEARCHES {
        for (key, items) in [
            (json!(1), json!([0, "1", 1])),
            (json!({"a":[1]}), json!([{"a":[0]}, {"a":["1"]}, {"a":[1]}])),
        ] {
            let error = search(source, key, items).expect_err("invalid element before the match");
            assert_eq!(error.code(), Code::ExpressionEvaluation);
            assert_eq!(
                error.message(),
                "cannot compare string and number for equality"
            );
        }
    }
}

#[test]
fn membership_keeps_operand_diagnostics() {
    for (source, expected) in SEARCHES.into_iter().zip([
        "membership requires an array, found null",
        "membership requires an array, found null",
        "function `list.contains` expects array, found null",
    ]) {
        let error = search(source, json!(1), Value::Null).expect_err("array required");
        assert_eq!(error.code(), Code::ExpressionEvaluation);
        assert_eq!(error.message(), expected, "{source}");
    }
}
