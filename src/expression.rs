mod ast;
mod eval;
mod lexer;
mod parser;

pub(crate) use ast::Expr;
pub(crate) use eval::{Scope, evaluate};

pub(crate) fn parse(input: &str) -> Result<Expr, crate::Error> {
    parser::parse(input)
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
}
