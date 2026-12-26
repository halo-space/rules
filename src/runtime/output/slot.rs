use serde::Serialize;

use crate::Error;
use crate::limits::resource_limit_error;
use crate::size::Budget;

/// One checked position in the output. Dropping it before commit changes
/// neither the item count nor the staged byte budget.
pub(in crate::runtime) struct Slot<'a, T> {
    items: &'a mut Vec<T>,
    staged: &'a mut Budget,
}

impl<'a, T: Serialize> Slot<'a, T> {
    pub(super) fn new(
        items: &'a mut Vec<T>,
        staged: &'a mut Budget,
        maximum: usize,
        name: &str,
    ) -> Result<Self, Error> {
        check(items.len(), maximum, name)?;
        Ok(Self { items, staged })
    }

    /// Preview the envelope on a copy so only the completed item is charged.
    pub(in crate::runtime) fn preview(&self, envelope: &T) -> Result<Budget, Error> {
        let mut remaining = *self.staged;
        remaining.charge(envelope)?;
        Ok(remaining)
    }

    pub(in crate::runtime) fn commit(self, item: T) -> Result<(), Error> {
        self.staged.charge(&item)?;
        self.items.push(item);
        Ok(())
    }
}

fn check(current: usize, maximum: usize, resource: &str) -> Result<(), Error> {
    let attempted = current
        .checked_add(1)
        .ok_or_else(|| resource_limit_error(resource, maximum, usize::MAX))?;
    if attempted > maximum {
        return Err(resource_limit_error(resource, maximum, attempted));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Slot, check};
    use crate::error::Code;
    use crate::size::Budget;

    #[test]
    fn counter_overflow_returns_resource_error() {
        let error = check(usize::MAX, usize::MAX, "events")
            .expect_err("counter overflow should be rejected");

        assert_eq!(error.code(), Code::ResourceLimitExceeded);
    }

    #[test]
    fn counter_limit_is_checked_before_mutation() {
        let error =
            check(1, 1, "updates").expect_err("one past the counter limit should be rejected");

        assert_eq!(error.code(), Code::ResourceLimitExceeded);
    }

    #[test]
    fn preview_and_failed_commit_leave_the_slot_available() {
        let mut items = Vec::new();
        let mut bytes = Budget::new("decision bytes", 3);
        let slot = Slot::new(&mut items, &mut bytes, 1, "events").expect("empty output");
        assert_eq!(slot.preview(&"").expect("empty string").used(), 2);
        let error = slot.commit("ab").expect_err("four bytes");
        assert_eq!(error.location().unwrap().path(), "decision bytes");
        assert_eq!(bytes.used(), 0);
        assert_eq!(items.len(), 0);
        Slot::new(&mut items, &mut bytes, 1, "events")
            .expect("still available")
            .commit("a")
            .expect("three bytes");
        assert_eq!(bytes.used(), 3);
        assert_eq!(items, ["a"]);
    }
}
