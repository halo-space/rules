use serde::Serialize;

use crate::{Error, Route, Stats, error::limit, limits, size};

const RESOURCE: &str = "output bytes";

// Only the fixed framing is counted here. Replace each null with the
// encoded length of the actual field, including string quotes and escapes.
const NULL: usize = b"null".len();
const COMPLETE: usize = br#"{"type":"complete","node":null,"message":null}"#.len() - 2 * NULL;
const UNHANDLED: usize =
    br#"{"type":"unhandled","node":null,"route":null,"message":null}"#.len() - 3 * NULL;
const OUTPUT: usize = br#"{"id":null,"stats":null,"completions":[]}"#.len() - 2 * NULL;

/// Accumulate compact record sizes independently of the retained message budget.
pub(crate) struct Budget {
    maximum: usize,
    used: usize,
}

impl Budget {
    pub(crate) const fn new(maximum: usize) -> Self {
        Self { maximum, used: 0 }
    }

    /// The buffer has already admitted and measured the message.
    pub(crate) fn record(
        &mut self,
        node: &str,
        route: Option<&Route>,
        message: usize,
    ) -> Result<(), Error> {
        let (frame, label) = match route {
            Some(route) => (UNHANDLED, encoded(route)?),
            None => (COMPLETE, 0),
        };
        let comma = usize::from(self.used != 0);
        self.used = self.total([comma, frame, encoded(&node)?, label, message])?;
        Ok(())
    }

    pub(crate) fn finish(self, id: &str, stats: &Stats) -> Result<(), Error> {
        self.total([OUTPUT, encoded(&id)?, encoded(stats)?])?;
        Ok(())
    }

    fn total<const N: usize>(&self, parts: [usize; N]) -> Result<usize, Error> {
        let actual = parts
            .into_iter()
            .try_fold(self.used, usize::checked_add)
            .ok_or_else(|| limit(RESOURCE, self.maximum, usize::MAX))?;
        limits::check(RESOURCE, self.maximum, actual)?;
        Ok(actual)
    }
}

fn encoded(value: &impl Serialize) -> Result<usize, Error> {
    size::measure(value, usize::MAX, RESOURCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_does_not_commit_a_record() {
        let mut budget = Budget::new(usize::MAX);
        let error = budget.record("x", None, usize::MAX).unwrap_err();
        assert_eq!(error.code(), crate::error::Code::ResourceLimitExceeded);
        assert_eq!(budget.used, 0);
        budget.record("x", None, 30).expect("small completion");
        assert_eq!(budget.used, COMPLETE + 3 + 30);
    }
}
