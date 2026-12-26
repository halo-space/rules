use serde::{Deserialize, Serialize};

/// Rule compilation and execution errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// The rule document is not valid JSON.
    InvalidJson,
    /// The rule document violates the schema contract.
    InvalidSchema,
    DuplicateRuleId,
    DuplicatePatternBinding,
    UnknownPatternReference,
    UnknownExpressionReference,
    ExpressionParse,
    /// A rule expression failed while matching or rendering.
    ExpressionEvaluation,
    UnknownActionType,
    ActionTargetNotFound,
    InvalidFact,
    DuplicateFactId,
    PolicyConflict,
    InvalidCacheCapacity,
    /// A configured resource boundary rejected compilation or execution.
    ResourceLimitExceeded,
}
