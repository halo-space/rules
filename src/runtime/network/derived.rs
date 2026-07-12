use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::error::{Error, ErrorCode};
use crate::limits::resource_limit_error;

use super::super::memory::FactHandle;
use super::cardinality::Frontier;
use super::dependencies::Dependencies;
use super::keys::{Evaluation as CandidateKey, Frontier as FrontierKey};
use super::state::State;
use super::topology::PathId;

#[derive(Debug, Default)]
pub(super) struct Records {
    pub(super) evaluations: BTreeMap<CandidateKey, Result<bool, Error>>,
    pub(super) frontiers: BTreeMap<FrontierKey, Frontier>,
    pub(super) alpha_results: HashMap<(usize, FactHandle), Result<bool, Error>>,
    dependencies: Dependencies,
}

impl Records {
    fn usage(&self) -> Usage {
        Usage {
            evaluations: self.evaluations.len(),
            frontiers: self.frontiers.len(),
            dependencies: self.dependencies.len(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Usage {
    evaluations: usize,
    frontiers: usize,
    dependencies: usize,
}

impl Usage {
    fn checked_add(self, other: Self) -> Option<Self> {
        Some(Self {
            evaluations: self.evaluations.checked_add(other.evaluations)?,
            frontiers: self.frontiers.checked_add(other.frontiers)?,
            dependencies: self.dependencies.checked_add(other.dependencies)?,
        })
    }

    fn checked_sub(self, other: Self) -> Option<Self> {
        Some(Self {
            evaluations: self.evaluations.checked_sub(other.evaluations)?,
            frontiers: self.frontiers.checked_sub(other.frontiers)?,
            dependencies: self.dependencies.checked_sub(other.dependencies)?,
        })
    }

    fn with_evaluation(self, maximum: usize) -> Result<Self, Error> {
        let evaluations = checked_increment(self.evaluations, maximum, "network evaluations")?;
        Ok(Self {
            evaluations,
            ..self
        })
    }

    fn with_frontier(self, maximum: usize) -> Result<Self, Error> {
        let frontiers = checked_increment(self.frontiers, maximum, "network frontiers")?;
        Ok(Self { frontiers, ..self })
    }

    fn with_dependencies(self, additional: usize, maximum: usize) -> Result<Self, Error> {
        let dependencies = self
            .dependencies
            .checked_add(additional)
            .ok_or_else(|| resource_limit_error("network dependencies", maximum, usize::MAX))?;
        if dependencies > maximum {
            return Err(resource_limit_error(
                "network dependencies",
                maximum,
                dependencies,
            ));
        }
        Ok(Self {
            dependencies,
            ..self
        })
    }
}

#[derive(Debug)]
pub(super) struct Checkpoint {
    entries: Vec<(PathId, Records)>,
    usage: Usage,
}

impl State<'_> {
    pub(super) fn take_records(&mut self, paths: &BTreeSet<PathId>) -> Result<Checkpoint, Error> {
        let usage = self.selected_usage(paths)?;
        let remaining = self
            .usage
            .checked_sub(usage)
            .ok_or_else(|| invariant("selected path usage exceeds live usage"))?;
        let mut entries = Vec::new();
        entries.try_reserve(paths.len()).map_err(|_| {
            Error::new(
                ErrorCode::ResourceLimitExceeded,
                "unable to reserve selected path checkpoint",
            )
        })?;
        for path in paths {
            let records = self
                .derived
                .get_mut(path.0)
                .ok_or_else(|| invariant("selected path does not exist"))?;
            entries.push((*path, std::mem::take(records)));
        }
        self.usage = remaining;
        Ok(Checkpoint { entries, usage })
    }

    pub(super) fn swap_records(&mut self, mut checkpoint: Checkpoint) -> Result<Checkpoint, Error> {
        let mut current = Usage::default();
        for (path, _) in &checkpoint.entries {
            let records = self
                .derived
                .get(path.0)
                .ok_or_else(|| invariant("checkpoint path does not exist"))?;
            current = current
                .checked_add(records.usage())
                .ok_or_else(|| invariant("checkpoint path usage overflows"))?;
        }
        let preserved = self
            .usage
            .checked_sub(current)
            .ok_or_else(|| invariant("selected path usage exceeds live usage"))?;
        let restored = preserved
            .checked_add(checkpoint.usage)
            .ok_or_else(|| invariant("restored path usage overflows"))?;

        for (path, records) in &mut checkpoint.entries {
            let current = self
                .derived
                .get_mut(path.0)
                .ok_or_else(|| invariant("checkpoint path does not exist"))?;
            std::mem::swap(current, records);
        }
        checkpoint.usage = current;
        self.usage = restored;
        Ok(checkpoint)
    }

    pub(super) fn store_evaluation(
        &mut self,
        path: PathId,
        key: CandidateKey,
        result: Result<bool, Error>,
    ) -> Result<(), Error> {
        let records = self
            .derived
            .get(path.0)
            .ok_or_else(|| invariant("evaluation path does not exist"))?;
        let is_new = !records.evaluations.contains_key(&key);
        let additional = records.dependencies.additional_evaluation(&key);
        let mut next = self
            .usage
            .with_dependencies(additional, self.limits.max_network_dependencies)?;
        if is_new {
            next = next.with_evaluation(self.limits.max_network_evaluations)?;
        }

        let records = &mut self.derived[path.0];
        let recorded = records
            .dependencies
            .record_evaluation(&key)
            .ok_or_else(|| invariant("path dependency count overflowed"))?;
        if recorded != additional {
            return Err(invariant(
                "path dependency count changed during evaluation storage",
            ));
        }
        records.evaluations.insert(key, result);
        self.usage = next;
        Ok(())
    }

    pub(super) fn store_frontier(
        &mut self,
        path: PathId,
        key: FrontierKey,
        frontier: Frontier,
    ) -> Result<(), Error> {
        let records = self
            .derived
            .get(path.0)
            .ok_or_else(|| invariant("frontier path does not exist"))?;
        let is_new = !records.frontiers.contains_key(&key);
        let additional = records
            .dependencies
            .additional_frontier(&key, frontier.stopped_at());
        let mut next = self
            .usage
            .with_dependencies(additional, self.limits.max_network_dependencies)?;
        if is_new {
            next = next.with_frontier(self.limits.max_network_frontiers)?;
        }

        let records = &mut self.derived[path.0];
        let recorded = records
            .dependencies
            .record_frontier(&key, frontier.stopped_at())
            .ok_or_else(|| invariant("path dependency count overflowed"))?;
        if recorded != additional {
            return Err(invariant(
                "path dependency count changed during frontier storage",
            ));
        }
        records.frontiers.insert(key, frontier);
        self.usage = next;
        Ok(())
    }

    fn selected_usage(&self, paths: &BTreeSet<PathId>) -> Result<Usage, Error> {
        let mut usage = Usage::default();
        for path in paths {
            let records = self
                .derived
                .get(path.0)
                .ok_or_else(|| invariant("selected path does not exist"))?;
            usage = usage
                .checked_add(records.usage())
                .ok_or_else(|| invariant("selected path usage overflows"))?;
        }
        Ok(usage)
    }

    #[cfg(test)]
    pub(super) fn record_counts(&self, path: PathId) -> (usize, usize, usize, usize) {
        let records = &self.derived[path.0];
        (
            records.evaluations.len(),
            records.frontiers.len(),
            records.alpha_results.len(),
            records.dependencies.len(),
        )
    }

    #[cfg(test)]
    pub(super) fn usage_counts(&self) -> (usize, usize, usize) {
        (
            self.usage.evaluations,
            self.usage.frontiers,
            self.usage.dependencies,
        )
    }
}

fn checked_increment(current: usize, maximum: usize, resource: &str) -> Result<usize, Error> {
    let attempted = current
        .checked_add(1)
        .ok_or_else(|| resource_limit_error(resource, maximum, usize::MAX))?;
    if attempted > maximum {
        return Err(resource_limit_error(resource, maximum, attempted));
    }
    Ok(attempted)
}

fn invariant(message: &str) -> Error {
    Error::new(ErrorCode::InvalidFact, message)
}

#[cfg(test)]
mod tests {
    use super::Usage;
    use crate::ErrorCode;

    #[test]
    fn aggregate_dependency_overflow_returns_resource_error() {
        let usage = Usage {
            dependencies: usize::MAX,
            ..Usage::default()
        };

        let error = usage
            .with_dependencies(1, usize::MAX)
            .expect_err("overflow should fail");

        assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    }
}
