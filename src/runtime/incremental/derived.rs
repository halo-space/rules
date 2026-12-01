use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::error::{Error, ErrorCode};
use crate::limits::resource_limit_error;

use super::super::memory::FactHandle;
use super::keys::{Evaluation as CandidateKey, Frontier as FrontierKey};
use super::layout::PathId;
use super::links::Dependencies;
use super::mode::Frontier;
use super::store::State;

#[derive(Debug, Default)]
pub(super) struct Records {
    pub(super) evaluations: BTreeMap<CandidateKey, Result<bool, Error>>,
    pub(super) frontiers: BTreeMap<FrontierKey, Frontier>,
    pub(super) alpha_results: HashMap<(usize, FactHandle), Result<bool, Error>>,
    dependencies: Dependencies,
}

impl Records {
    fn remove_evaluation(&mut self, key: &CandidateKey) -> Option<(Result<bool, Error>, usize)> {
        let result = self.evaluations.remove(key)?;
        let Some(links) = self.dependencies.remove_evaluation(key) else {
            self.evaluations.insert(key.clone(), result.clone());
            return None;
        };
        Some((result, links))
    }

    fn remove_frontier(&mut self, key: &FrontierKey) -> Option<(Frontier, usize)> {
        let frontier = self.frontiers.remove(key)?;
        let Some(links) = self
            .dependencies
            .remove_frontier(key, frontier.stopped_at())
        else {
            self.frontiers.insert(key.clone(), frontier);
            return None;
        };
        Some((frontier, links))
    }

    pub(super) fn evaluation_keys(&self, handle: FactHandle) -> Vec<CandidateKey> {
        self.dependencies
            .evaluation_keys(handle)
            .unwrap_or_default()
    }

    pub(super) fn frontier_keys(&self, handle: FactHandle) -> Vec<FrontierKey> {
        self.dependencies.frontier_keys(handle).unwrap_or_default()
    }

    pub(super) fn alpha_keys(&self, handle: FactHandle) -> Vec<(usize, FactHandle)> {
        self.alpha_results
            .keys()
            .filter(|(_, candidate)| *candidate == handle)
            .copied()
            .collect()
    }
}

#[derive(Debug, Default)]
pub(super) struct RecordLog {
    changes: Vec<RecordChange>,
    evaluations: BTreeSet<(PathId, CandidateKey)>,
    frontiers: BTreeSet<(PathId, FrontierKey)>,
    alpha_results: BTreeSet<(PathId, (usize, FactHandle))>,
}

#[derive(Debug)]
enum RecordChange {
    Evaluation {
        path: PathId,
        key: CandidateKey,
        previous: Option<Result<bool, Error>>,
    },
    Frontier {
        path: PathId,
        key: FrontierKey,
        previous: Option<Frontier>,
    },
    AlphaResult {
        path: PathId,
        key: (usize, FactHandle),
        previous: Option<Result<bool, Error>>,
    },
}

impl RecordLog {
    fn evaluation(
        &mut self,
        path: PathId,
        key: CandidateKey,
        previous: Option<Result<bool, Error>>,
    ) {
        if self.evaluations.insert((path, key.clone())) {
            self.changes.push(RecordChange::Evaluation {
                path,
                key,
                previous,
            });
        }
    }

    fn frontier(&mut self, path: PathId, key: FrontierKey, previous: Option<Frontier>) {
        if self.frontiers.insert((path, key.clone())) {
            self.changes.push(RecordChange::Frontier {
                path,
                key,
                previous,
            });
        }
    }

    fn alpha_result(
        &mut self,
        path: PathId,
        key: (usize, FactHandle),
        previous: Option<Result<bool, Error>>,
    ) {
        if self.alpha_results.insert((path, key)) {
            self.changes.push(RecordChange::AlphaResult {
                path,
                key,
                previous,
            });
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
    fn checked_sub(self, other: Self) -> Option<Self> {
        Some(Self {
            evaluations: self.evaluations.checked_sub(other.evaluations)?,
            frontiers: self.frontiers.checked_sub(other.frontiers)?,
            dependencies: self.dependencies.checked_sub(other.dependencies)?,
        })
    }

    fn with_evaluation(self, maximum: usize) -> Result<Self, Error> {
        let evaluations = checked_increment(self.evaluations, maximum, "evaluations")?;
        Ok(Self {
            evaluations,
            ..self
        })
    }

    fn with_frontier(self, maximum: usize) -> Result<Self, Error> {
        let frontiers = checked_increment(self.frontiers, maximum, "frontiers")?;
        Ok(Self { frontiers, ..self })
    }

    fn with_dependencies(self, additional: usize, maximum: usize) -> Result<Self, Error> {
        let dependencies = self
            .dependencies
            .checked_add(additional)
            .ok_or_else(|| resource_limit_error("dependencies", maximum, usize::MAX))?;
        if dependencies > maximum {
            return Err(resource_limit_error("dependencies", maximum, dependencies));
        }
        Ok(Self {
            dependencies,
            ..self
        })
    }
}

impl State<'_> {
    pub(super) fn begin_record_txn(&mut self) -> Result<(), Error> {
        if self.record_log.is_some() {
            return Err(invariant("record transaction is already active"));
        }
        self.record_log = Some(RecordLog::default());
        Ok(())
    }

    pub(super) fn commit_record_txn(&mut self) -> Result<(), Error> {
        if self.record_log.take().is_none() {
            return Err(invariant("record transaction is not active"));
        }
        Ok(())
    }

    pub(super) fn rollback_record_txn(&mut self) -> Result<(), Error> {
        let Some(log) = self.record_log.take() else {
            return Err(invariant("record transaction is not active"));
        };
        for change in log.changes.into_iter().rev() {
            match change {
                RecordChange::Evaluation {
                    path,
                    key,
                    previous,
                } => self.restore_evaluation(path, key, previous)?,
                RecordChange::Frontier {
                    path,
                    key,
                    previous,
                } => self.restore_frontier(path, key, previous)?,
                RecordChange::AlphaResult {
                    path,
                    key,
                    previous,
                } => self.restore_alpha_result(path, key, previous),
            }
        }
        Ok(())
    }

    fn log_evaluation(&mut self, path: PathId, key: &CandidateKey) {
        let Some(log) = self.record_log.as_mut() else {
            return;
        };
        let previous = self.derived[path.0].evaluations.get(key).cloned();
        log.evaluation(path, key.clone(), previous);
    }

    fn log_frontier(&mut self, path: PathId, key: &FrontierKey) {
        let Some(log) = self.record_log.as_mut() else {
            return;
        };
        let previous = self.derived[path.0].frontiers.get(key).copied();
        log.frontier(path, key.clone(), previous);
    }

    pub(super) fn log_alpha_result(&mut self, path: PathId, key: (usize, FactHandle)) {
        let Some(log) = self.record_log.as_mut() else {
            return;
        };
        let previous = self.derived[path.0].alpha_results.get(&key).cloned();
        log.alpha_result(path, key, previous);
    }

    fn restore_evaluation(
        &mut self,
        path: PathId,
        key: CandidateKey,
        previous: Option<Result<bool, Error>>,
    ) -> Result<(), Error> {
        if self.derived[path.0].evaluations.contains_key(&key) {
            self.remove_evaluation(path, &key)?;
        }
        if let Some(result) = previous {
            self.store_evaluation(path, key, result)?;
        }
        Ok(())
    }

    fn restore_frontier(
        &mut self,
        path: PathId,
        key: FrontierKey,
        previous: Option<Frontier>,
    ) -> Result<(), Error> {
        if self.derived[path.0].frontiers.contains_key(&key) {
            self.remove_frontier(path, &key)?;
        }
        if let Some(frontier) = previous {
            self.store_frontier(path, key, frontier)?;
        }
        Ok(())
    }

    fn restore_alpha_result(
        &mut self,
        path: PathId,
        key: (usize, FactHandle),
        previous: Option<Result<bool, Error>>,
    ) {
        let results = &mut self.derived[path.0].alpha_results;
        results.remove(&key);
        if let Some(result) = previous {
            results.insert(key, result);
        }
    }

    pub(super) fn remove_evaluation(
        &mut self,
        path: PathId,
        key: &CandidateKey,
    ) -> Result<Option<Result<bool, Error>>, Error> {
        self.log_evaluation(path, key);
        let Some((result, links)) = self.derived[path.0].remove_evaluation(key) else {
            return Err(invariant("evaluation dependency is missing"));
        };
        self.usage = self
            .usage
            .checked_sub(Usage {
                evaluations: 1,
                dependencies: links,
                ..Usage::default()
            })
            .ok_or_else(|| invariant("evaluation usage underflowed"))?;
        Ok(Some(result))
    }

    pub(super) fn remove_frontier(
        &mut self,
        path: PathId,
        key: &FrontierKey,
    ) -> Result<Option<Frontier>, Error> {
        self.log_frontier(path, key);
        let Some((frontier, links)) = self.derived[path.0].remove_frontier(key) else {
            return Err(invariant("frontier dependency is missing"));
        };
        self.usage = self
            .usage
            .checked_sub(Usage {
                frontiers: 1,
                dependencies: links,
                ..Usage::default()
            })
            .ok_or_else(|| invariant("frontier usage underflowed"))?;
        Ok(Some(frontier))
    }

    pub(super) fn remove_alpha_result(
        &mut self,
        path: PathId,
        key: (usize, FactHandle),
    ) -> Option<Result<bool, Error>> {
        self.log_alpha_result(path, key);
        self.derived[path.0].alpha_results.remove(&key)
    }

    pub(super) fn store_evaluation(
        &mut self,
        path: PathId,
        key: CandidateKey,
        result: Result<bool, Error>,
    ) -> Result<(), Error> {
        self.log_evaluation(path, &key);
        let records = self
            .derived
            .get(path.0)
            .ok_or_else(|| invariant("evaluation path does not exist"))?;
        let is_new = !records.evaluations.contains_key(&key);
        let additional = records.dependencies.additional_evaluation(&key);
        let mut next = self
            .usage
            .with_dependencies(additional, self.limits.max_dependencies)?;
        if is_new {
            next = next.with_evaluation(self.limits.max_evaluations)?;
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
        self.log_frontier(path, &key);
        let previous = self
            .derived
            .get(path.0)
            .ok_or_else(|| invariant("frontier path does not exist"))?
            .frontiers
            .get(&key)
            .copied();
        if previous == Some(frontier) {
            return Ok(());
        }

        let before = self.usage;
        if let Some(previous) = previous {
            let records = &mut self.derived[path.0];
            let removed = records
                .dependencies
                .remove_frontier(&key, previous.stopped_at())
                .ok_or_else(|| invariant("frontier dependency is missing"))?;
            self.usage = self
                .usage
                .checked_sub(Usage {
                    dependencies: removed,
                    ..Usage::default()
                })
                .ok_or_else(|| invariant("frontier dependency usage underflowed"))?;
        }

        let is_new = previous.is_none();
        let additional = self.derived[path.0]
            .dependencies
            .additional_frontier(&key, frontier.stopped_at());
        let mut next = match self
            .usage
            .with_dependencies(additional, self.limits.max_dependencies)
        {
            Ok(next) => next,
            Err(error) => {
                self.restore_frontier_state(path, key, previous, before)?;
                return Err(error);
            }
        };
        if is_new {
            next = match next.with_frontier(self.limits.max_frontiers) {
                Ok(next) => next,
                Err(error) => {
                    self.restore_frontier_state(path, key, previous, before)?;
                    return Err(error);
                }
            };
        }

        let records = &mut self.derived[path.0];
        let recorded = records
            .dependencies
            .record_frontier(&key, frontier.stopped_at())
            .ok_or_else(|| invariant("path dependency count overflowed"))?;
        if recorded != additional {
            self.restore_frontier_state(path, key, previous, before)?;
            return Err(invariant(
                "path dependency count changed during frontier storage",
            ));
        }
        records.frontiers.insert(key, frontier);
        self.usage = next;
        Ok(())
    }

    fn restore_frontier_state(
        &mut self,
        path: PathId,
        key: FrontierKey,
        previous: Option<Frontier>,
        usage: Usage,
    ) -> Result<(), Error> {
        let records = &mut self.derived[path.0];
        if let Some(frontier) = records.frontiers.remove(&key) {
            records
                .dependencies
                .remove_frontier(&key, frontier.stopped_at())
                .ok_or_else(|| invariant("frontier rollback dependency is missing"))?;
        }
        if let Some(frontier) = previous {
            records
                .dependencies
                .record_frontier(&key, frontier.stopped_at())
                .ok_or_else(|| invariant("frontier rollback dependency overflowed"))?;
            records.frontiers.insert(key, frontier);
        }
        self.usage = usage;
        Ok(())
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
