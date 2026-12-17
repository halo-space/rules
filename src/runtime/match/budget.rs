use crate::error::{Error, ErrorCode};
use crate::limits::resource_limit_error;

pub(super) struct Budget {
    pub(super) visits: usize,
    pub(super) bindings: usize,
    max_visits: usize,
}

impl Budget {
    pub(super) const fn new(max_visits: usize) -> Self {
        Self {
            visits: 0,
            bindings: 0,
            max_visits,
        }
    }

    pub(super) fn record(&mut self, count: usize) -> Result<(), Error> {
        self.bindings = self
            .bindings
            .checked_add(count)
            .ok_or_else(|| resource_limit_error("bindings", usize::MAX, usize::MAX))?;
        Ok(())
    }

    pub(super) fn visit_candidate(&mut self) -> Result<(), Error> {
        let attempted = self.visits.checked_add(1).ok_or_else(|| {
            resource_limit_error("matcher candidate visits", self.max_visits, usize::MAX)
        })?;
        if attempted > self.max_visits {
            return Err(resource_limit_error(
                "matcher candidate visits",
                self.max_visits,
                attempted,
            ));
        }
        self.visits = attempted;
        Ok(())
    }
}

pub(super) fn expanded_count(
    bindings: usize,
    candidates: usize,
    maximum: usize,
) -> Result<usize, Error> {
    let count = bindings
        .checked_mul(candidates)
        .ok_or_else(|| resource_limit_error("partial bindings", maximum, usize::MAX))?;
    if count > maximum {
        return Err(resource_limit_error("partial bindings", maximum, count));
    }
    Ok(count)
}

pub(super) fn push_bounded<T>(
    values: &mut Vec<T>,
    value: T,
    maximum: usize,
    resource: &str,
) -> Result<(), Error> {
    reserve_bounded(values, 1, maximum, resource)?;
    values.push(value);
    Ok(())
}

pub(super) fn reserve_bounded<T>(
    values: &mut Vec<T>,
    additional: usize,
    maximum: usize,
    resource: &str,
) -> Result<(), Error> {
    let attempted = values
        .len()
        .checked_add(additional)
        .ok_or_else(|| resource_limit_error(resource, maximum, usize::MAX))?;
    if attempted > maximum {
        return Err(resource_limit_error(resource, maximum, attempted));
    }

    values.try_reserve(additional).map_err(|_| {
        Error::new(
            ErrorCode::ResourceLimitExceeded,
            format!("unable to reserve capacity for {resource}"),
        )
    })
}
