use super::{FactHandle, Row};
use crate::Error;
use crate::error::Code;
use crate::limits::{Run, resource_limit_error};

const PARTIAL: &str = "partial bindings";

pub(super) struct Budget {
    pub(super) visits: usize,
    pub(super) bindings: usize,
    max_visits: usize,
    max_bindings: usize,
    max_total_bindings: usize,
}

impl Budget {
    pub(super) const fn new(limits: &Run) -> Self {
        Self {
            visits: 0,
            bindings: 0,
            max_visits: limits.max_visits,
            max_bindings: limits.max_bindings,
            max_total_bindings: limits.max_total_bindings,
        }
    }

    pub(super) fn visit_candidate(&mut self) -> Result<(), Error> {
        self.visits = check("matcher candidate visits", self.visits, 1, self.max_visits)?;
        Ok(())
    }

    /// Temporary handles are bounded by the pattern, but are not output rows.
    pub(super) fn select(
        &self,
        selected: &mut Vec<FactHandle>,
        handle: FactHandle,
    ) -> Result<(), Error> {
        reserve_bounded(selected, 1, self.max_bindings, PARTIAL)?;
        selected.push(handle);
        Ok(())
    }

    pub(super) fn expand<'a>(
        &mut self,
        prefixes: usize,
        candidates: usize,
    ) -> Result<Vec<Row<'a>>, Error> {
        let count = prefixes
            .checked_mul(candidates)
            .ok_or_else(|| resource_limit_error(PARTIAL, self.max_bindings, usize::MAX))?;
        let mut rows = Vec::new();
        self.reserve(&mut rows, count)?;
        Ok(rows)
    }

    /// Check both ceilings before allocating or sharing any more prefixes.
    pub(super) fn reserve(&mut self, rows: &mut Vec<Row<'_>>, count: usize) -> Result<(), Error> {
        check(PARTIAL, rows.len(), count, self.max_bindings)?;
        let total = check("bindings", self.bindings, count, self.max_total_bindings)?;
        allocate(rows, count, PARTIAL)?;
        self.bindings = total;
        Ok(())
    }
}

fn check(resource: &str, current: usize, count: usize, maximum: usize) -> Result<usize, Error> {
    let attempted = current
        .checked_add(count)
        .ok_or_else(|| resource_limit_error(resource, maximum, usize::MAX))?;
    if attempted > maximum {
        return Err(resource_limit_error(resource, maximum, attempted));
    }
    Ok(attempted)
}

pub(super) fn reserve_bounded<T>(
    values: &mut Vec<T>,
    additional: usize,
    maximum: usize,
    resource: &str,
) -> Result<(), Error> {
    check(resource, values.len(), additional, maximum)?;
    allocate(values, additional, resource)
}

fn allocate<T>(values: &mut Vec<T>, additional: usize, resource: &str) -> Result<(), Error> {
    values.try_reserve(additional).map_err(|_| {
        Error::new(
            Code::ResourceLimitExceeded,
            format!("unable to reserve capacity for {resource}"),
        )
    })
}
