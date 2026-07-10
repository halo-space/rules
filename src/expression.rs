mod ast;
mod eval;
mod lexer;
mod parser;

use std::collections::HashSet;

pub(crate) use ast::Expr;
pub(crate) use eval::{Scope, evaluate};

pub(crate) fn parse(input: &str) -> Result<Expr, crate::Error> {
    parser::parse(input)
}

pub(crate) fn references(expr: &Expr) -> HashSet<String> {
    let mut references = HashSet::new();
    collect_references(expr, &mut references);
    references
}

fn collect_references(expr: &Expr, references: &mut HashSet<String>) {
    match expr {
        Expr::Literal(_) => {}
        Expr::Path(path) => {
            references.insert(path.root.clone());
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
    use crate::ErrorCode;

    #[test]
    fn parses_field_comparison() {
        let expr = parse("order.amount >= 10000").expect("expression should parse");

        assert!(format!("{expr:?}").contains("order"));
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

        assert_eq!(error.code(), &ErrorCode::ExpressionEvalError);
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
}
