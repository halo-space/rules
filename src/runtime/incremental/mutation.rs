use std::collections::BTreeSet;

use crate::Fact;
use crate::error::{Code, Error};
use crate::limits::resource_limit_error;

use super::super::input::{validate_fact, validate_fact_bytes};
use super::super::memory::{FactHandle, ReplaceError, Stored};
use super::budget::Bounds;
use super::layout::PathId;
use super::lookup::{LookupChange, LookupError, LookupIndex, LookupSlot};
use super::store::State;

type RestartStates = BTreeSet<(PathId, usize, Vec<FactHandle>)>;

enum Undo {
    #[cfg(any(test, feature = "internal-bench"))]
    Insert {
        identity: (String, String),
        handle: FactHandle,
    },
    Update {
        handle: FactHandle,
        previous: Stored,
    },
    Retract {
        identity: (String, String),
        handle: FactHandle,
        previous: Stored,
    },
}

enum LookupUndo {
    Change {
        key: (PathId, usize),
        change: LookupChange,
    },
    Disabled {
        key: (PathId, usize),
        index: LookupIndex,
    },
}

#[derive(Clone, Copy)]
enum LookupMutation<'a> {
    #[cfg(any(test, feature = "internal-bench"))]
    Insert {
        handle: FactHandle,
        fact: &'a Fact,
    },
    Replace {
        handle: FactHandle,
        old_fact: &'a Fact,
        new_fact: &'a Fact,
    },
    Remove {
        handle: FactHandle,
        fact: &'a Fact,
    },
}

impl<'a> State<'a> {
    #[cfg(test)]
    pub(crate) fn new(
        index: &'a super::layout::Index,
        limits: crate::Limits,
    ) -> Result<Self, Error> {
        Self::load(index, limits, Vec::new())
    }

    pub(crate) fn load(
        index: &'a super::layout::Index,
        limits: crate::Limits,
        facts: Vec<Fact>,
    ) -> Result<Self, Error> {
        Self::bounded(index, limits, facts, Bounds::default())
    }

    pub(super) fn bounded(
        index: &'a super::layout::Index,
        limits: crate::Limits,
        facts: Vec<Fact>,
        bounds: Bounds,
    ) -> Result<Self, Error> {
        if facts.len() > limits.max_facts {
            return Err(resource_limit_error("facts", limits.max_facts, facts.len()));
        }

        let mut state = Self::empty(index, limits, bounds);
        for fact in facts {
            validate_fact(&fact)?;
            validate_fact_bytes(&fact, limits.max_fact_bytes)?;
            let identity = (fact.fact_type.clone(), fact.id.clone());
            if state.identities.contains_key(&identity) {
                return Err(Error::new(
                    Code::DuplicateFactId,
                    format!("duplicate fact identity: {}:{}", identity.0, identity.1),
                ));
            }
            let handle = state.memory.insert(fact);
            state.identities.insert(identity, handle);
        }
        state.rebuild_paths(&index.all_paths())?;
        Ok(state)
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(crate) fn insert(&mut self, fact: Fact) -> Result<(), Error> {
        let attempted = self
            .identities
            .len()
            .checked_add(1)
            .ok_or_else(|| resource_limit_error("facts", self.limits.max_facts, usize::MAX))?;
        if attempted > self.limits.max_facts {
            return Err(resource_limit_error(
                "facts",
                self.limits.max_facts,
                attempted,
            ));
        }
        validate_fact(&fact)?;
        validate_fact_bytes(&fact, self.limits.max_fact_bytes)?;
        let identity = (fact.fact_type.clone(), fact.id.clone());
        let fact_type = fact.fact_type.clone();
        if self.identities.contains_key(&identity) {
            return Err(Error::new(
                Code::DuplicateFactId,
                format!("duplicate fact identity: {}:{}", identity.0, identity.1),
            ));
        }

        let paths = self.index.affected_paths(&fact.fact_type);
        let handle = self.memory.insert(fact);
        self.identities.insert(identity.clone(), handle);
        let Some(current) = self.memory.fact(handle).cloned() else {
            self.rollback(Undo::Insert { identity, handle })?;
            return Err(invariant("inserted Fact handle is not live"));
        };
        let lookup_changes = match self.update_lookups(
            &paths,
            &fact_type,
            LookupMutation::Insert {
                handle,
                fact: &current,
            },
        ) {
            Ok(changes) => changes,
            Err(error) => {
                self.rollback(Undo::Insert { identity, handle })?;
                return Err(error);
            }
        };
        if let Err(error) = self.propagate_insert(&paths, &current.fact_type, handle) {
            let record_result = self.rollback_record_txn();
            let memory_result = self.rollback(Undo::Insert { identity, handle });
            let lookup_result = self.rollback_lookups(lookup_changes);
            record_result?;
            memory_result?;
            lookup_result?;
            return Err(error);
        }
        Ok(())
    }

    pub(crate) fn update(&mut self, fact: Fact) -> Result<(), Error> {
        validate_fact(&fact)?;
        validate_fact_bytes(&fact, self.limits.max_fact_bytes)?;
        let identity = (fact.fact_type.clone(), fact.id.clone());
        let handle = *self.identities.get(&identity).ok_or_else(|| {
            Error::new(
                Code::InvalidFact,
                format!("update target not found: {}:{}", identity.0, identity.1),
            )
        })?;
        let paths = self.index.affected_paths(&fact.fact_type);
        let previous = match self.memory.replace(handle, fact) {
            Ok(previous) => previous,
            Err(ReplaceError::Missing) => {
                return Err(invariant("update target handle is not live"));
            }
            Err(ReplaceError::RevisionOverflow) => {
                return Err(revision_limit_error());
            }
        };
        let Some(current) = self.memory.fact(handle).cloned() else {
            if !self.memory.restore_replaced(handle, previous) {
                return Err(invariant("update rollback failed"));
            }
            return Err(invariant("updated Fact handle is not live"));
        };
        let lookup_changes = match self.update_lookups(
            &paths,
            &identity.0,
            LookupMutation::Replace {
                handle,
                old_fact: &previous.fact,
                new_fact: &current,
            },
        ) {
            Ok(changes) => changes,
            Err(error) => {
                if !self.memory.restore_replaced(handle, previous) {
                    return Err(invariant("update rollback failed"));
                }
                return Err(error);
            }
        };
        if let Err(error) = self.propagate_update(&paths, &identity.0, handle) {
            let record_result = self.rollback_record_txn();
            let memory_result = self.rollback(Undo::Update { handle, previous });
            let lookup_result = self.rollback_lookups(lookup_changes);
            record_result?;
            memory_result?;
            lookup_result?;
            return Err(error);
        }
        Ok(())
    }

    pub(crate) fn retract(&mut self, fact_type: &str, id: &str) -> Result<(), Error> {
        let identity = (fact_type.to_owned(), id.to_owned());
        let handle = self.identities.remove(&identity).ok_or_else(|| {
            Error::new(
                Code::InvalidFact,
                format!("retract target not found: {fact_type}:{id}"),
            )
        })?;
        let paths = self.index.affected_paths(fact_type);
        let Some(previous) = self.memory.remove(handle) else {
            self.identities.insert(identity, handle);
            return Err(invariant("retract target handle is not live"));
        };
        let lookup_changes = match self.update_lookups(
            &paths,
            fact_type,
            LookupMutation::Remove {
                handle,
                fact: &previous.fact,
            },
        ) {
            Ok(changes) => changes,
            Err(error) => {
                if !self.memory.restore(handle, previous) {
                    return Err(invariant("retract rollback failed"));
                }
                self.identities.insert(identity, handle);
                return Err(error);
            }
        };
        if let Err(error) = self.propagate_retract(&paths, fact_type, handle) {
            let record_result = self.rollback_record_txn();
            let memory_result = self.rollback(Undo::Retract {
                identity,
                handle,
                previous,
            });
            let lookup_result = self.rollback_lookups(lookup_changes);
            record_result?;
            memory_result?;
            lookup_result?;
            return Err(error);
        }
        Ok(())
    }

    #[cfg(any(test, feature = "internal-bench"))]
    fn propagate_insert(
        &mut self,
        paths: &BTreeSet<PathId>,
        fact_type: &str,
        handle: FactHandle,
    ) -> Result<(), Error> {
        self.begin_record_txn()?;
        self.propagate_handle(paths, fact_type, handle)?;
        self.commit_record_txn()
    }

    fn propagate_update(
        &mut self,
        paths: &BTreeSet<PathId>,
        fact_type: &str,
        handle: FactHandle,
    ) -> Result<(), Error> {
        self.begin_record_txn()?;
        self.invalidate_paths(paths, fact_type, handle, false)?;
        self.propagate_handle(paths, fact_type, handle)?;
        self.commit_record_txn()
    }

    fn propagate_retract(
        &mut self,
        paths: &BTreeSet<PathId>,
        fact_type: &str,
        handle: FactHandle,
    ) -> Result<(), Error> {
        self.begin_record_txn()?;
        let restarts = self.invalidate_paths(paths, fact_type, handle, true)?;
        self.propagate_restarts(restarts)?;
        self.commit_record_txn()
    }

    fn propagate_handle(
        &mut self,
        paths: &BTreeSet<PathId>,
        fact_type: &str,
        handle: FactHandle,
    ) -> Result<(), Error> {
        let mut visits = super::budget::Visits::new(self.limits.max_visits);
        let mut propagated = BTreeSet::new();
        for path_id in paths {
            #[cfg(test)]
            {
                self.rebuilds[path_id.0] += 1;
            }
            let pattern_count = self.index.paths[path_id.0].patterns.len();
            for pattern_index in 0..pattern_count {
                if self.index.paths[path_id.0].patterns[pattern_index].fact_type != fact_type {
                    continue;
                }
                self.visit_entry(
                    super::layout::Entry {
                        path: *path_id,
                        pattern_index,
                    },
                    handle,
                    &mut visits,
                    &mut propagated,
                )?;
            }
        }
        Ok(())
    }

    fn propagate_restarts(&mut self, restarts: RestartStates) -> Result<(), Error> {
        let mut visits = super::budget::Visits::new(self.limits.max_visits);
        let mut propagated = BTreeSet::new();
        for (path, pattern_index, prefix) in restarts {
            let mut prefix = prefix;
            self.walk(
                super::layout::Entry {
                    path,
                    pattern_index: 0,
                },
                None,
                pattern_index,
                &mut prefix,
                &mut visits,
                &mut propagated,
            )?;
        }
        Ok(())
    }

    fn invalidate_paths(
        &mut self,
        paths: &BTreeSet<PathId>,
        fact_type: &str,
        handle: FactHandle,
        _retract: bool,
    ) -> Result<RestartStates, Error> {
        let mut restarts = RestartStates::new();
        for path_id in paths {
            let position = self.candidate_position(fact_type, handle);
            let evaluation_keys = self.derived[path_id.0].evaluation_keys(handle);
            for key in evaluation_keys {
                let prefix_contains = key.prefix.contains(&handle);
                if !prefix_contains && key.candidate == handle {
                    restarts.insert((*path_id, key.pattern_index, key.prefix.clone()));
                }
                self.remove_evaluation(*path_id, &key)?;
            }

            let alpha_keys = self.derived[path_id.0].alpha_keys(handle);
            for key in alpha_keys {
                self.remove_alpha_result(*path_id, key);
            }

            let frontier_keys = self.derived[path_id.0].frontier_keys(handle);
            for key in frontier_keys {
                let prefix_contains = key.prefix.contains(&handle);
                let Some(frontier) = self.derived[path_id.0].frontiers.get(&key).copied() else {
                    return Err(invariant("frontier dependency key is missing"));
                };
                self.remove_frontier(*path_id, &key)?;
                if !prefix_contains {
                    self.store_frontier(
                        *path_id,
                        key.clone(),
                        super::mode::Frontier::Open {
                            next_candidate: position,
                        },
                    )?;
                    restarts.insert((*path_id, key.pattern_index, key.prefix.clone()));
                }
                if prefix_contains && frontier.stopped_at() == Some(handle) {
                    return Err(invariant("frontier dependency prefix is inconsistent"));
                }
            }

            let frontier_keys = self.derived[path_id.0]
                .frontiers
                .keys()
                .filter(|key| {
                    self.index.paths[path_id.0].patterns[key.pattern_index].fact_type == fact_type
                        && !key.prefix.contains(&handle)
                })
                .cloned()
                .collect::<Vec<_>>();
            for key in frontier_keys {
                let candidate_is_eligible = self
                    .lookup_candidates_ref(*path_id, key.pattern_index, &key.prefix)
                    .is_none_or(|candidates| candidates.contains(&handle));
                if !candidate_is_eligible {
                    continue;
                }
                let Some(frontier) = self.derived[path_id.0].frontiers.get(&key).copied() else {
                    continue;
                };
                let rewind = match frontier {
                    super::mode::Frontier::Open { next_candidate } => (next_candidate > position)
                        .then_some(super::mode::Frontier::Open {
                            next_candidate: position,
                        }),
                    super::mode::Frontier::Witness { handle: stopped }
                    | super::mode::Frontier::Failed { handle: stopped } => {
                        let stopped_position = self
                            .memory
                            .candidate_handles(fact_type)
                            .binary_search(&stopped)
                            .ok();
                        stopped_position
                            .filter(|stopped_position| *stopped_position > position)
                            .map(|_| super::mode::Frontier::Open {
                                next_candidate: position,
                            })
                    }
                };
                if let Some(rewound) = rewind {
                    self.store_frontier(*path_id, key.clone(), rewound)?;
                    restarts.insert((*path_id, key.pattern_index, key.prefix.clone()));
                }
            }
        }
        Ok(restarts)
    }

    fn candidate_position(&self, fact_type: &str, handle: FactHandle) -> usize {
        self.memory
            .candidate_handles(fact_type)
            .binary_search(&handle)
            .unwrap_or_else(|position| position)
    }

    fn update_lookups(
        &mut self,
        paths: &BTreeSet<PathId>,
        fact_type: &str,
        mutation: LookupMutation<'_>,
    ) -> Result<Vec<LookupUndo>, Error> {
        let mut changes = Vec::new();
        for path_id in paths {
            let pattern_count = self.index.paths[path_id.0].patterns.len();
            for pattern_index in 0..pattern_count {
                if self.index.paths[path_id.0].patterns[pattern_index].fact_type != fact_type {
                    continue;
                }
                let key = (*path_id, pattern_index);
                let applied = match self.lookups.get_mut(&key) {
                    Some(LookupSlot::Ready(index)) => match mutation {
                        #[cfg(any(test, feature = "internal-bench"))]
                        LookupMutation::Insert { handle, fact } => index.insert(handle, fact),
                        LookupMutation::Replace {
                            handle,
                            old_fact,
                            new_fact,
                        } => index.replace(handle, old_fact, new_fact),
                        LookupMutation::Remove { handle, fact } => index.remove(handle, fact),
                    },
                    Some(LookupSlot::Disabled) => Ok(LookupChange::None),
                    None => continue,
                };
                match applied {
                    Ok(LookupChange::None) => {}
                    Ok(change) => changes.push(LookupUndo::Change { key, change }),
                    Err(LookupError::Unsupported) => {
                        let Some(LookupSlot::Ready(index)) =
                            self.lookups.insert(key, LookupSlot::Disabled)
                        else {
                            let rollback = self.rollback_lookups(changes);
                            rollback?;
                            return Err(invariant("lookup slot changed during disable"));
                        };
                        changes.push(LookupUndo::Disabled { key, index });
                    }
                    Err(LookupError::Invariant) => {
                        let rollback = self.rollback_lookups(changes);
                        rollback?;
                        return Err(invariant("lookup index state is inconsistent"));
                    }
                }
            }
        }
        Ok(changes)
    }

    fn rollback_lookups(&mut self, changes: Vec<LookupUndo>) -> Result<(), Error> {
        for change in changes.into_iter().rev() {
            match change {
                LookupUndo::Change { key, change } => {
                    let Some(LookupSlot::Ready(index)) = self.lookups.get_mut(&key) else {
                        return Err(invariant("lookup rollback slot is not ready"));
                    };
                    if index.undo(change).is_err() {
                        return Err(invariant("lookup rollback change failed"));
                    }
                }
                LookupUndo::Disabled { key, index } => {
                    let Some(slot) = self.lookups.get_mut(&key) else {
                        return Err(invariant("lookup rollback slot is missing"));
                    };
                    if !matches!(slot, LookupSlot::Disabled) {
                        return Err(invariant("lookup rollback slot is not disabled"));
                    }
                    *slot = LookupSlot::Ready(index);
                }
            }
        }
        Ok(())
    }

    fn rollback(&mut self, undo: Undo) -> Result<(), Error> {
        let restored = match undo {
            #[cfg(any(test, feature = "internal-bench"))]
            Undo::Insert { identity, handle } => {
                self.identities.remove(&identity);
                self.memory.rollback_insert(handle)
            }
            Undo::Update { handle, previous } => self.memory.restore_replaced(handle, previous),
            Undo::Retract {
                identity,
                handle,
                previous,
            } => {
                let restored = self.memory.restore(handle, previous);
                if restored {
                    self.identities.insert(identity, handle);
                }
                restored
            }
        };
        if !restored {
            return Err(invariant("incremental transaction rollback failed"));
        }
        Ok(())
    }
}

fn invariant(message: &str) -> Error {
    Error::new(Code::InvalidFact, message)
}

fn revision_limit_error() -> Error {
    Error::new(
        Code::ResourceLimitExceeded,
        "fact revision limit exceeded: revision cannot advance beyond u64::MAX",
    )
}
