use crate::Error;
use crate::error::Phase;

/// Keep the operation that failed until the rule and pattern indexes are known.
#[derive(Debug)]
pub(super) enum Failure {
    Pattern(Error),
    Condition(Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Pattern(error)
    }
}

impl Failure {
    pub(super) fn locate(self, rule: usize, pattern: usize) -> Error {
        let (error, field) = match self {
            Self::Pattern(error) => (error, ""),
            Self::Condition(error) => (error, ".where"),
        };
        error.at(
            Phase::Match,
            format!("rules[{rule}].when[{pattern}]{field}"),
        )
    }
}
