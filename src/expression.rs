mod ast;
mod eval;
mod lexer;
mod parser;

use std::collections::HashSet;

pub(crate) use ast::{Expr, Path};
pub(crate) use eval::{Scope, evaluate};

pub(crate) fn parse(input: &str) -> Result<Expr, crate::Error> {
    parser::parse(input)
}

pub(crate) fn references(expr: &Expr) -> HashSet<String> {
    let mut references = HashSet::new();
    collect_references(expr, &mut references);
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

fn collect_references(expr: &Expr, references: &mut HashSet<String>) {
    match expr {
        Expr::Literal(_) => {}
        Expr::Array(items) => {
            for item in items {
                collect_references(item, references);
            }
        }
        Expr::Path(path) => {
            references.insert(path.root.clone());
        }
        Expr::Call { args, .. } => {
            for arg in args {
                collect_references(arg, references);
            }
        }
        Expr::Unary { expr, .. } => collect_references(expr, references),
        Expr::Binary { left, right, .. } => {
            collect_references(left, references);
            collect_references(right, references);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::eval::{Scope, evaluate};
    use super::parser::parse;
    use super::{Expr, split_conjunction};
    use crate::ErrorCode;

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
