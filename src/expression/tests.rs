use std::collections::HashMap;

use serde_json::json;

use super::operand::Operand;
use super::parser;
use super::{Budget, Scope, evaluate};
use super::{Expr, references, split_conjunction};
use crate::{
    Error,
    error::Code,
    limits::{Compile, Run},
};

fn parse(input: &str) -> Result<Expr, Error> {
    parser::parse(input, &Compile::default(), &super::Functions::default())
}

#[test]
fn reads_borrow_lists_and_recheck_replacements() -> Result<(), Error> {
    let limits = Run {
        max_value_bytes: 3,
        ..Run::default()
    };
    let budget = Budget::run(&limits);
    let values = HashMap::from([("rhs".to_owned(), json!({"items":[1],"large":[10]}))]);
    let path = parser::path("rhs.items", &Compile::default())?;
    let items = &values["rhs"]["items"];
    let mut scope = Scope::with(&values, &budget, 0);
    for _ in 0..2 {
        let Operand::Input(list) = scope.read(&path)? else {
            panic!("a read-only list must stay borrowed");
        };
        assert!(std::ptr::eq(list, items));
    }
    let large = parser::path("rhs.large", &Compile::default())?;
    for _ in 0..2 {
        assert_eq!(
            scope.read(&large).unwrap_err().code(),
            Code::ResourceLimitExceeded
        );
    }
    scope.insert("rhs".into(), json!({"items":[10]}));
    assert_eq!(
        scope.read(&path).unwrap_err().code(),
        Code::ResourceLimitExceeded
    );
    scope.insert("rhs".into(), json!({"items":[2]}));
    assert_eq!(scope.read(&path)?.into_owned(), json!([2]));
    Ok(())
}

#[test]
fn parses_field_comparison() {
    let expr = parse("order.amount >= 10000").expect("expression should parse");

    assert!(format!("{expr:?}").contains("order"));
}

#[test]
fn splits_only_top_level_conjunctions_in_source_order() {
    let expr =
        parse("a.value && (b.value || c.value) && d.value").expect("expression should parse");

    let predicates = split_conjunction(expr);

    assert_eq!(predicates.len(), 3);
    assert!(matches!(&predicates[0], Expr::Path(path) if path.root == "a"));
    assert!(matches!(&predicates[1], Expr::Binary { .. }));
    assert!(matches!(&predicates[2], Expr::Path(path) if path.root == "d"));
}

#[test]
fn collects_unique_references_in_first_source_order() {
    let expr = parse("z.left == z.right || a.value == 1").expect("expression should parse");

    assert_eq!(references(&expr), vec!["z", "a"]);
}

#[test]
fn evaluates_matching_order() {
    let expr =
        parse("order.amount >= 10000 && order.status == 'paid'").expect("expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert(
        "order".to_owned(),
        json!({
            "amount": 10000,
            "status": "paid"
        }),
    );

    let result = evaluate(&expr, &scope).expect("expression should evaluate");

    assert_eq!(result, json!(true));
}

#[test]
fn evaluates_non_matching_order() {
    let expr =
        parse("order.amount >= 10000 && order.status == 'paid'").expect("expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert(
        "order".to_owned(),
        json!({
            "amount": 50,
            "status": "paid"
        }),
    );

    let result = evaluate(&expr, &scope).expect("expression should evaluate");

    assert_eq!(result, json!(false));
}

#[test]
fn rejects_non_boolean_logical_operand() {
    let expr = parse("order.amount && true").expect("expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert("order".to_owned(), json!({ "amount": 10000 }));

    let error = evaluate(&expr, &scope).expect_err("logical operand should fail");

    assert_eq!(error.code(), Code::ExpressionEvaluation);
}

#[test]
fn supports_parentheses_and_not() {
    let expr = parse("!(user.level == 'blocked')").expect("expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert("user".to_owned(), json!({ "level": "vip" }));

    let result = evaluate(&expr, &scope).expect("expression should evaluate");

    assert_eq!(result, json!(true));
}

#[test]
fn compares_integer_float_boundaries_without_overflow() {
    let cases = [
        ("value.number < 9223372036854775808.0", json!(i64::MAX)),
        ("value.number > -9223372036854775808.0", json!(i64::MIN + 1)),
        ("value.number < 18446744073709551616.0", json!(u64::MAX)),
        ("value.number > -0.5", json!(0)),
    ];

    for (source, number) in cases {
        let expr = parse(source).expect("expression should parse");
        let budget = Budget::run(&Run::default());
        let mut scope = Scope::new(&budget);
        scope.insert("value".to_owned(), json!({ "number": number }));

        let result = evaluate(&expr, &scope).expect("comparison should evaluate");

        assert_eq!(result, json!(true), "expression: {source}");
    }
}

#[test]
fn evaluates_arithmetic_with_precedence_and_negation() {
    let expr = parse("-(value.base + 2) * 3 + 20 / 2").expect("expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert("value".to_owned(), json!({ "base": 1 }));

    let result = evaluate(&expr, &scope).expect("expression should evaluate");

    assert_eq!(result, json!(1.0));
}

#[test]
fn evaluates_array_membership_with_strict_types() {
    let matching = parse("user.level in ['vip', 'svip']").expect("expression should parse");
    let not_matching = parse("user.level not in ['blocked']").expect("expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert("user".to_owned(), json!({ "level": "vip" }));

    assert_eq!(
        evaluate(&matching, &scope).expect("membership should evaluate"),
        json!(true)
    );
    assert_eq!(
        evaluate(&not_matching, &scope).expect("membership should evaluate"),
        json!(true)
    );

    let invalid = parse("1 in ['1']").expect("expression should parse");
    let error = evaluate(&invalid, &Scope::new(&Budget::run(&Run::default())))
        .expect_err("types must remain strict");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
}

#[test]
fn compares_composite_values_with_recursive_numeric_semantics() {
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert(
        "left".to_owned(),
        json!({
            "array": [1, { "number": 9_007_199_254_740_993_u64 }],
            "object": { "nested": [1] },
            "ordered": [1, 2],
            "typed": { "value": 1 }
        }),
    );
    scope.insert(
        "right".to_owned(),
        json!({
            "array": [1.0, { "number": 9_007_199_254_740_992.0 }],
            "object": { "nested": [1.0] },
            "ordered": [2, 1],
            "typed": { "value": "1" }
        }),
    );

    for (source, expected) in [
        ("left.object == right.object", true),
        ("left.array == right.array", false),
        ("left.ordered == right.ordered", false),
        ("left.array != right.array", true),
    ] {
        let expr = parse(source).expect("expression should parse");
        assert_eq!(
            evaluate(&expr, &scope).expect("composite equality should evaluate"),
            json!(expected),
            "expression: {source}"
        );
    }

    let typed = parse("left.typed == right.typed").expect("expression should parse");
    let error = evaluate(&typed, &scope).expect_err("nested types must remain strict");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
}

#[test]
fn composite_membership_uses_recursive_equality() {
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert("needle".to_owned(), json!({ "value": [1.0] }));
    scope.insert("collection".to_owned(), json!({ "values": [[1], [2]] }));

    for source in [
        "needle.value in collection.values",
        "list.contains(collection.values, needle.value)",
    ] {
        let expr = parse(source).expect("expression should parse");
        assert_eq!(
            evaluate(&expr, &scope).expect("membership should evaluate"),
            json!(true),
            "expression: {source}"
        );
    }
}

#[test]
fn borrowed_fact_scope_preserves_envelope_data_and_root_paths() {
    let fact = crate::Fact::new(
        "order",
        "order-1",
        json!({
            "id": "business-id",
            "type": "business-type",
            "amount": 100,
            "nested": { "status": "paid" }
        }),
    );
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert_fact("order", &fact);

    for (source, expected) in [
        ("order.id", json!("order-1")),
        ("order.type", json!("order")),
        ("order.amount", json!(100)),
        ("order.data.id", json!("business-id")),
        ("order.data.type", json!("business-type")),
        ("order.nested.status", json!("paid")),
        ("order.missing", json!(null)),
    ] {
        let expr = parse(source).expect("expression should parse");
        assert_eq!(
            evaluate(&expr, &scope).expect("Fact path should evaluate"),
            expected,
            "expression: {source}"
        );
    }

    let root = parse("order").expect("root expression should parse");
    assert_eq!(
        evaluate(&root, &scope).expect("Fact root should evaluate"),
        json!({
            "id": "order-1",
            "type": "order",
            "amount": 100,
            "nested": { "status": "paid" },
            "data": {
                "id": "business-id",
                "type": "business-type",
                "amount": 100,
                "nested": { "status": "paid" }
            }
        })
    );
}

#[test]
fn distinguishes_explicit_null_from_missing_paths() {
    let fact = crate::Fact::new(
        "order",
        "order-1",
        json!({"status": null, "profile": {"email": "a@example.com"}}),
    );
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert_fact("order", &fact);

    for (source, expected) in [
        ("exists(order.status)", true),
        ("is_null(order.status)", true),
        ("is_missing(order.status)", false),
        ("exists(order.profile.email)", true),
        ("is_missing(order.profile.phone)", true),
        ("is_null(order.profile.phone)", false),
    ] {
        let expr = parse(source).expect("presence expression should parse");
        assert_eq!(
            evaluate(&expr, &scope).expect("presence expression should evaluate"),
            json!(expected),
            "expression: {source}"
        );
    }
}

#[test]
fn evaluates_array_indexes_and_quoted_object_keys() {
    let expr = parse("order.items[0].price == 12 && payload[\"risk-level\"] == 'high'")
        .expect("indexed expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert(
        "order".to_owned(),
        json!({"items": [{"price": 12}, {"price": 20}]}),
    );
    scope.insert("payload".to_owned(), json!({"risk-level": "high"}));

    assert_eq!(
        evaluate(&expr, &scope).expect("index should evaluate"),
        json!(true)
    );

    for (source, expected) in [
        ("order.items[4]", json!(null)),
        ("is_missing(order.items[4])", json!(true)),
        ("is_null(order.items[0].missing)", json!(false)),
    ] {
        let expr = parse(source).expect("index expression should parse");
        assert_eq!(
            evaluate(&expr, &scope).expect("index should evaluate"),
            expected
        );
    }
}

#[test]
fn optional_access_suppresses_shape_errors() {
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert("user".to_owned(), json!({"profile": "legacy"}));
    scope.insert("order".to_owned(), json!({"items": null}));

    let safe = parse("user.profile?.email == null && order.items?[0] == null")
        .expect("optional path should parse");
    assert_eq!(
        evaluate(&safe, &scope).expect("safe path should evaluate"),
        json!(true)
    );

    let plain = parse("user.profile.email").expect("plain path should parse");
    assert!(evaluate(&plain, &scope).is_err());
}

#[test]
fn evaluates_string_list_and_date_functions() {
    let source = r"
            string.contains(string.lower(user.name), 'risk')
            && string.startsWith(user.code, 'R-')
            && string.endsWith(user.code, '-1')
            && string.length(string.trim(user.label)) == 3
            && string.upper('vip') == 'VIP'
            && list.contains(user.levels, 'vip')
            && list.length(user.levels) == 2
            && date.after(user.updatedAt, user.createdAt)
            && date.before(user.createdAt, user.updatedAt)
            && date.between(user.createdAt, user.createdAt, user.updatedAt)
        ";
    let expr = parse(source).expect("expression should parse");
    let budget = Budget::run(&Run::default());
    let mut scope = Scope::new(&budget);
    scope.insert(
        "user".to_owned(),
        json!({
            "name": "Risk Team",
            "code": "R-1",
            "label": " vip ",
            "levels": ["vip", "svip"],
            "createdAt": "2026-07-10T10:00:00+08:00",
            "updatedAt": "2026-07-10T03:00:01Z"
        }),
    );

    let result = evaluate(&expr, &scope).expect("functions should evaluate");

    assert_eq!(result, json!(true));
}

#[test]
fn rejects_invalid_arithmetic_and_function_calls() {
    for source in [
        "1 / 0",
        "1 % 0",
        "18446744073709551615 + 1",
        "'1' + 1",
        "1 in 1",
        "date.before('2026-01-01', '2026-01-02')",
    ] {
        let expr = parse(source).expect("expression should parse");
        let error = evaluate(&expr, &Scope::new(&Budget::run(&Run::default())))
            .expect_err("evaluation should fail");

        assert_eq!(error.code(), Code::ExpressionEvaluation);
    }

    for source in ["host.call(1)", "string.contains('a')"] {
        let error = parse(source).expect_err("function signature should fail parsing");

        assert_eq!(error.code(), Code::ExpressionParse);
    }
}

#[test]
fn variable_fields_keep_input_identity_but_never_borrow_other_slots() -> Result<(), Error> {
    use crate::{Compiler, Fact};

    let plan = Compiler::new().plan(
        json!({
            "schemaVersion":"1.0","id":"reads","payloads":[{"name":"p","value":{"items":["p"]}}],
            "rules":[{"id":"check","when":[{"type":"order","as":"o"}],"then":[],"vars":[
                {"name":"root","expression":"o.data"},
                {"name":"a","expression":"o.items[0]"},
                {"name":"b","expression":"root['items'][0]"},
                {"name":"c","expression":"p.items[0]"},
                {"name":"list","expression":"[a]"},
                {"name":"local","expression":"list[0]"}
            ]}]
        })
        .into(),
    )?;
    let budget = Budget::run(&Run::default());
    let orders = ["first", "second"].map(|text| Fact::new("order", text, json!({"items":[text]})));
    let mut scope = Scope::with(plan.payloads(), &budget, 1);
    scope.bind_vars(plan.rules()[0].vars.as_deref());
    let condition = parse("a == b && exists(c) && local == a")?;
    for order in &orders {
        scope.insert_fact("o", order);
        assert_eq!(evaluate(&condition, &scope)?, json!(true));
        for (name, expected) in [
            ("a", &order.data["items"][0]),
            ("b", &order.data["items"][0]),
            ("c", &plan.payloads()["p"]["items"][0]),
        ] {
            let path = parser::path(name, &Compile::default())?;
            let Operand::Input(value) = scope.read(&path)? else {
                panic!("input field must remain borrowed");
            };
            assert!(std::ptr::eq(value, expected));
        }
        let local = parser::path("local", &Compile::default())?;
        let Operand::Local(value) = scope.read(&local)? else {
            panic!("a projection from a constructed array must be local");
        };
        assert_eq!(value, &order.data["items"][0]);
    }
    Ok(())
}
