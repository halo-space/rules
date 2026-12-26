use super::Failure;
use crate::Error;
use crate::error::Code;
use crate::expression::{Expr, Scope, evaluate as evaluate_expr};

pub(super) fn evaluate(expr: &Expr, scope: &Scope<'_>) -> Result<bool, Failure> {
    evaluate_expr(expr, scope)
        .and_then(|value| {
            value.as_bool().ok_or_else(|| {
                Error::new(
                    Code::ExpressionEvaluation,
                    "pattern where expression must evaluate to boolean",
                )
            })
        })
        .map_err(Failure::Condition)
}
