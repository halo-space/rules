use serde_json::Value;

use super::{bounds::Bounds, calls::Calls, function::Custom};
use crate::{
    Error,
    limits::{Compile, Run},
    size,
};

/// Shared by every expression scope within one compilation or one run.
#[derive(Debug)]
pub(crate) struct Budget {
    calls: Calls,
    pub(crate) values: Bounds,
    pub(super) args: usize,
    pub(super) vars: usize,
    pub(super) pending: usize,
}

impl Budget {
    /// The second budget accumulates retained values across declarations.
    pub(crate) fn prepare(limits: &Compile) -> (Self, size::Budget) {
        let bytes = size::Budget::new("payload bytes", limits.max_payload_bytes);
        let values = Bounds::new(bytes, limits.max_expression_depth, "payload depth");
        let calls = Calls::new(
            limits.max_calls,
            limits.max_call_bytes,
            limits.max_expression_depth,
        );
        (
            Self {
                calls,
                values,
                args: limits.max_args_bytes,
                pending: limits.max_pending_bytes,
                // Static payloads have no rule variables.
                vars: 0,
            },
            bytes,
        )
    }

    pub(crate) fn run(limits: &Run) -> Self {
        let bytes = size::Budget::new("value bytes", limits.max_value_bytes);
        Self {
            calls: Calls::new(
                limits.max_calls,
                limits.max_call_bytes,
                limits.max_value_depth,
            ),
            values: Bounds::new(bytes, limits.max_value_depth, "value depth"),
            args: limits.max_args_bytes,
            pending: limits.max_pending_bytes,
            vars: limits.max_vars_bytes,
        }
    }

    pub(super) fn call(
        &self,
        function: &Custom,
        args: impl Iterator<Item = Value>,
    ) -> Result<Value, Error> {
        self.calls.reserve()?;
        let args = args.collect::<Vec<_>>();
        self.calls.charge(function.call(&args)?)
    }
}
