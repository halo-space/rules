use std::fmt::{self, Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    code: ErrorCode,
    message: String,
    path: Option<String>,
    rule_id: Option<String>,
    location: Option<ErrorLocation>,
}

/// Stable phase and path information attached to a compiler or runtime error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorLocation {
    phase: ErrorPhase,
    path: String,
}

/// Execution phase that produced an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPhase {
    /// Rule parsing and compilation.
    Compile,
    /// Fact matching and expression evaluation.
    Match,
    /// Selected action execution.
    Action,
    /// Fact input validation.
    Fact,
    /// Resource budget enforcement.
    Limit,
}

impl ErrorLocation {
    /// Returns the phase that produced the error.
    #[must_use]
    pub const fn phase(&self) -> ErrorPhase {
        self.phase
    }

    /// Returns the stable rule, pattern, or action path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}

impl Error {
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            path: None,
            rule_id: None,
            location: None,
        }
    }

    #[must_use]
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    #[must_use]
    pub fn with_rule_id(mut self, rule_id: impl Into<String>) -> Self {
        self.rule_id = Some(rule_id.into());
        self
    }

    /// Attaches a structured phase and path to this error.
    #[must_use]
    pub fn with_location(mut self, phase: ErrorPhase, path: impl Into<String>) -> Self {
        self.location = Some(ErrorLocation {
            phase,
            path: path.into(),
        });
        self
    }

    #[must_use]
    pub const fn code(&self) -> &ErrorCode {
        &self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    #[must_use]
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    #[must_use]
    pub fn rule_id(&self) -> Option<&str> {
        self.rule_id.as_deref()
    }

    /// Returns structured location metadata when available.
    #[must_use]
    pub const fn location(&self) -> Option<&ErrorLocation> {
        self.location.as_ref()
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)?;
        if let Some(rule_id) = &self.rule_id {
            write!(f, " [rule={rule_id}]")?;
        }
        if let Some(path) = &self.path {
            write!(f, " [path={path}]")?;
        }
        if let Some(location) = &self.location {
            write!(
                f,
                " [phase={:?}, location={}]",
                location.phase, location.path
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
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
    HitPolicyConflict,
    InvalidCacheCapacity,
    ResourceLimitExceeded,
}
