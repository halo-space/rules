use crate::error::{Code, Error};
use crate::limits::resource_limit_error;
use crate::runtime::memory::FactHandle;

/// Bounds on retained incremental records, separate from scan limits.
#[derive(Debug, Clone, Copy)]
pub(super) struct Bounds {
    pub evaluations: usize,
    pub frontiers: usize,
    pub dependencies: usize,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            evaluations: 1_000_000,
            frontiers: 100_000,
            dependencies: 4_000_000,
        }
    }
}

pub(super) struct Visits {
    count: usize,
    maximum: usize,
}

impl Visits {
    pub(super) const fn new(maximum: usize) -> Self {
        Self { count: 0, maximum }
    }

    pub(super) fn visit(&mut self, rule_id: &str) -> Result<(), Error> {
        visit_candidate(&mut self.count, self.maximum, rule_id)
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

pub(super) fn clone_prefixes(
    prefixes: &[Vec<FactHandle>],
    maximum: usize,
) -> Result<Vec<Vec<FactHandle>>, Error> {
    let mut cloned = Vec::new();
    reserve_bounded(&mut cloned, prefixes.len(), maximum, "partial bindings")?;
    cloned.extend_from_slice(prefixes);
    Ok(cloned)
}

pub(super) fn visit_candidate(
    visits: &mut usize,
    maximum: usize,
    rule_id: &str,
) -> Result<(), Error> {
    let attempted = visits.checked_add(1).ok_or_else(|| {
        resource_limit_error("matcher candidate visits", maximum, usize::MAX)
            .with_rule_id(rule_id.to_owned())
    })?;
    if attempted > maximum {
        return Err(
            resource_limit_error("matcher candidate visits", maximum, attempted)
                .with_rule_id(rule_id.to_owned()),
        );
    }
    *visits = attempted;
    Ok(())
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
            Code::ResourceLimitExceeded,
            format!("unable to reserve capacity for {resource}"),
        )
    })
}
