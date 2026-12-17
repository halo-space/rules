use crate::error::{Error, ErrorCode, Phase};
use crate::expression::{Expr, Scope, evaluate as evaluate_expr};

pub(crate) fn evaluate(expr: &Expr, scope: &Scope<'_>) -> Result<bool, Error> {
    let value = evaluate_expr(expr, scope)?;
    value.as_bool().ok_or_else(|| {
        Error::new(
            ErrorCode::ExpressionEvaluation,
            "pattern where expression must evaluate to boolean",
        )
    })
}

/// Matchers report the same source for a predicate failure or a pattern limit.
pub(super) fn locate(error: Error, rule: usize, pattern: usize) -> Error {
    let field = if *error.code() == ErrorCode::ExpressionEvaluation {
        ".where"
    } else {
        ""
    };
    error.at(
        Phase::Match,
        format!("rules[{rule}].when[{pattern}]{field}"),
    )
}
