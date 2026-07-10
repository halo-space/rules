mod ast;
mod eval;
mod lexer;
mod parser;

use std::collections::HashSet;

pub(crate) use ast::{Expr, Path};
pub(crate) use eval::{NumberKey, Scope, evaluate, number_key};

pub(crate) fn parse(input: &str, limits: &crate::Limits) -> Result<Expr, crate::Error> {
    parser::parse(input, limits)
}

pub(crate) fn is_identifier(value: &str) -> bool {
    lexer::is_identifier(value)
}

pub(crate) fn references(expr: &Expr) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut references = Vec::new();
    collect_references(expr, &mut seen, &mut references);
    references
}

pub(crate) fn split_conjunction(expr: Expr) -> Vec<Expr> {
    let mut predicates = Vec::new();
    collect_conjunction(expr, &mut predicates);
    predicates
}

fn collect_conjunction(expr: Expr, predicates: &mut Vec<Expr>) {
    match expr {
        Expr::Binary {
            left,
            op: ast::BinaryOp::And,
            right,
        } => {
            collect_conjunction(*left, predicates);
            collect_conjunction(*right, predicates);
        }
        expr => predicates.push(expr),
    }
}

pub(crate) fn equality_paths(expr: &Expr) -> Option<(&Path, &Path)> {
    let Expr::Binary {
        left,
        op: ast::BinaryOp::Eq,
        right,
    } = expr
    else {
        return None;
    };
    let (Expr::Path(left), Expr::Path(right)) = (left.as_ref(), right.as_ref()) else {
        return None;
    };
    Some((left, right))
}

fn collect_references(expr: &Expr, seen: &mut HashSet<String>, references: &mut Vec<String>) {
    match expr {
        Expr::Literal(_) => {}
        Expr::Array(items) => {
            for item in items {
                collect_references(item, seen, references);
            }
        }
        Expr::Path(path) => {
            if seen.insert(path.root.clone()) {
                references.push(path.root.clone());
            }
        }
        Expr::Call { args, .. } => {
            for arg in args {
                collect_references(arg, seen, references);
            }
        }
        Expr::Unary { expr, .. } => collect_references(expr, seen, references),
        Expr::Binary { left, right, .. } => {
            collect_references(left, seen, references);
            collect_references(right, seen, references);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::eval::{Scope, evaluate};
    use super::parser;
    use super::{Expr, references, split_conjunction};
    use crate::{Error, ErrorCode, Limits};

    fn parse(input: &str) -> Result<Expr, Error> {
        parser::parse(input, &Limits::default())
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
        let expr = parse("order.amount >= 10000 && order.status == 'paid'")
            .expect("expression should parse");
        let mut scope = Scope::new();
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
        let expr = parse("order.amount >= 10000 && order.status == 'paid'")
            .expect("expression should parse");
        let mut scope = Scope::new();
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
        let mut scope = Scope::new();
        scope.insert("order".to_owned(), json!({ "amount": 10000 }));

        let error = evaluate(&expr, &scope).expect_err("logical operand should fail");

        assert_eq!(error.code(), &ErrorCode::ExpressionEvaluation);
    }

    #[test]
    fn supports_parentheses_and_not() {
        let expr = parse("!(user.level == 'blocked')").expect("expression should parse");
        let mut scope = Scope::new();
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
            let mut scope = Scope::new();
            scope.insert("value".to_owned(), json!({ "number": number }));

            let result = evaluate(&expr, &scope).expect("comparison should evaluate");

            assert_eq!(result, json!(true), "expression: {source}");
        }
    }

    #[test]
    fn evaluates_arithmetic_with_precedence_and_negation() {
        let expr = parse("-(value.base + 2) * 3 + 20 / 2").expect("expression should parse");
        let mut scope = Scope::new();
        scope.insert("value".to_owned(), json!({ "base": 1 }));

        let result = evaluate(&expr, &scope).expect("expression should evaluate");

        assert_eq!(result, json!(1.0));
    }

    #[test]
    fn evaluates_array_membership_with_strict_types() {
        let matching = parse("user.level in ['vip', 'svip']").expect("expression should parse");
        let not_matching = parse("user.level not in ['blocked']").expect("expression should parse");
        let mut scope = Scope::new();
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
        let error = evaluate(&invalid, &Scope::new()).expect_err("types must remain strict");
        assert_eq!(error.code(), &ErrorCode::ExpressionEvaluation);
    }

    #[test]
    fn compares_composite_values_with_recursive_numeric_semantics() {
        let mut scope = Scope::new();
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
        assert_eq!(error.code(), &ErrorCode::ExpressionEvaluation);
    }

    #[test]
    fn composite_membership_uses_recursive_equality() {
        let mut scope = Scope::new();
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
        let mut scope = Scope::new();
        scope.insert_fact("order".to_owned(), &fact);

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
        let mut scope = Scope::new();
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
            let error = evaluate(&expr, &Scope::new()).expect_err("evaluation should fail");

            assert_eq!(error.code(), &ErrorCode::ExpressionEvaluation);
        }

        for source in ["host.call(1)", "string.contains('a')"] {
            let error = parse(source).expect_err("function signature should fail parsing");

            assert_eq!(error.code(), &ErrorCode::ExpressionParse);
        }
    }
}
