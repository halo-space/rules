use crate::error::{Error, ErrorCode};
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
