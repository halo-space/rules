/// Rule compilation and execution errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    InvalidJson,
    InvalidSchema,
    DuplicateRuleId,
    DuplicatePatternBinding,
    UnknownPatternReference,
    UnknownExpressionReference,
    ExpressionParse,
    ExpressionEvaluation,
    UnknownActionType,
    ActionTargetNotFound,
    InvalidFact,
    DuplicateFactId,
    PolicyConflict,
    InvalidCacheCapacity,
    ResourceLimitExceeded,
}
