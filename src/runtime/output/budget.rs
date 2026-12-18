use serde::Serialize;

use crate::Error;
use crate::limits::resource_limit_error;
use crate::size::Budget;

/// Check entry count before bytes and append only after both checks pass.
pub(super) fn push<T: Serialize>(
    staged: &mut Budget,
    items: &mut Vec<T>,
    item: T,
    max: usize,
    name: &str,
) -> Result<(), Error> {
    increment(items.len(), max, name)?;
    staged.charge(&item)?;
    items.push(item);
    Ok(())
}

pub(super) fn increment(current: usize, maximum: usize, resource: &str) -> Result<usize, Error> {
    let attempted = current
        .checked_add(1)
        .ok_or_else(|| resource_limit_error(resource, maximum, usize::MAX))?;
    if attempted > maximum {
        return Err(resource_limit_error(resource, maximum, attempted));
    }
    Ok(attempted)
}

#[cfg(test)]
mod tests {
    use super::increment;
    use crate::error::Code;

    #[test]
    fn counter_overflow_returns_resource_error() {
        let error = increment(usize::MAX, usize::MAX, "events")
            .expect_err("counter overflow should be rejected");

        assert_eq!(error.code(), &Code::ResourceLimitExceeded);
    }

    #[test]
    fn counter_limit_is_checked_before_mutation() {
        let error =
            increment(1, 1, "updates").expect_err("one past the counter limit should be rejected");

        assert_eq!(error.code(), &Code::ResourceLimitExceeded);
    }
}
