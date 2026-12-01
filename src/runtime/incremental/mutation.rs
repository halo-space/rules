use std::collections::BTreeSet;

use crate::error::{Error, ErrorCode};
use crate::limits::resource_limit_error;
use crate::model::Fact;

use super::super::input::{validate_fact, validate_fact_bytes};
use super::super::memory::{FactHandle, ReplaceError, Stored};
use super::derived::Checkpoint;
use super::layout::PathId;
use super::lookup::{LookupChange, LookupError, LookupIndex, LookupSlot};
use super::store::State;

enum Undo {
    #[cfg(test)]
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
    #[cfg(test)]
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
        if facts.len() > limits.max_facts {
            return Err(resource_limit_error("facts", limits.max_facts, facts.len()));
        }

        let mut state = Self::empty(index, limits);
        state.payloads = super::super::eval_payloads(&index.payloads)?;
        for fact in facts {
            validate_fact(&fact)?;
            validate_fact_bytes(&fact, limits.max_fact_bytes)?;
            let identity = (fact.fact_type.clone(), fact.id.clone());
            if state.identities.contains_key(&identity) {
                return Err(Error::new(
                    ErrorCode::DuplicateFactId,
                    format!("duplicate fact identity: {}:{}", identity.0, identity.1),
                ));
            }
            let handle = state.memory.insert(fact);
            state.identities.insert(identity, handle);
        }
        state.rebuild_paths(&index.all_paths())?;
        Ok(state)
    }

    #[cfg(test)]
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
                ErrorCode::DuplicateFactId,
                format!("duplicate fact identity: {}:{}", identity.0, identity.1),
            ));
        }

        let paths = self.index.affected_paths(&fact.fact_type);
        let previous = self.take_records(&paths)?;
        let handle = self.memory.insert(fact);
        self.identities.insert(identity.clone(), handle);
        let Some(current) = self.memory.fact(handle).cloned() else {
            let _empty = self.swap_records(previous)?;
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
                let _empty = self.swap_records(previous)?;
                self.rollback(Undo::Insert { identity, handle })?;
                return Err(error);
            }
        };
        self.rebuild_or_rollback(
            &paths,
            previous,
            Undo::Insert { identity, handle },
            lookup_changes,
        )
    }

    pub(crate) fn update(&mut self, fact: Fact) -> Result<(), Error> {
        validate_fact(&fact)?;
        validate_fact_bytes(&fact, self.limits.max_fact_bytes)?;
        let identity = (fact.fact_type.clone(), fact.id.clone());
        let handle = *self.identities.get(&identity).ok_or_else(|| {
            Error::new(
                ErrorCode::InvalidFact,
                format!("update target not found: {}:{}", identity.0, identity.1),
            )
        })?;
        let paths = self.index.affected_paths(&fact.fact_type);
        let previous_records = self.take_records(&paths)?;
        let previous = match self.memory.replace(handle, fact) {
            Ok(previous) => previous,
            Err(ReplaceError::Missing) => {
                let _empty = self.swap_records(previous_records)?;
                return Err(invariant("update target handle is not live"));
            }
            Err(ReplaceError::RevisionOverflow) => {
                let _empty = self.swap_records(previous_records)?;
                return Err(revision_limit_error());
            }
        };
        let Some(current) = self.memory.fact(handle).cloned() else {
            let _empty = self.swap_records(previous_records)?;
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
                let _empty = self.swap_records(previous_records)?;
                if !self.memory.restore_replaced(handle, previous) {
                    return Err(invariant("update rollback failed"));
                }
                return Err(error);
            }
        };
        self.rebuild_or_rollback(
            &paths,
            previous_records,
            Undo::Update { handle, previous },
            lookup_changes,
        )
    }

    pub(crate) fn retract(&mut self, fact_type: &str, id: &str) -> Result<(), Error> {
        let identity = (fact_type.to_owned(), id.to_owned());
        let handle = self.identities.remove(&identity).ok_or_else(|| {
            Error::new(
                ErrorCode::InvalidFact,
                format!("retract target not found: {fact_type}:{id}"),
            )
        })?;
        let paths = self.index.affected_paths(fact_type);
        let previous_records = self.take_records(&paths)?;
        let Some(previous) = self.memory.remove(handle) else {
            self.identities.insert(identity, handle);
            let _empty = self.swap_records(previous_records)?;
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
                let _empty = self.swap_records(previous_records)?;
                if !self.memory.restore(handle, previous) {
                    return Err(invariant("retract rollback failed"));
                }
                self.identities.insert(identity, handle);
                return Err(error);
            }
        };
        self.rebuild_or_rollback(
            &paths,
            previous_records,
            Undo::Retract {
                identity,
                handle,
                previous,
            },
            lookup_changes,
        )
    }

    fn rebuild_or_rollback(
        &mut self,
        paths: &BTreeSet<PathId>,
        previous: Checkpoint,
        undo: Undo,
        lookup_changes: Vec<LookupUndo>,
    ) -> Result<(), Error> {
        if let Err(error) = self.rebuild_paths(paths) {
            let _discarded = self.swap_records(previous)?;
            let memory_result = self.rollback(undo);
            let lookup_result = self.rollback_lookups(lookup_changes);
            memory_result?;
            lookup_result?;
            return Err(error);
        }
        Ok(())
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
                        #[cfg(test)]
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
            #[cfg(test)]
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
    Error::new(ErrorCode::InvalidFact, message)
}

fn revision_limit_error() -> Error {
    Error::new(
        ErrorCode::ResourceLimitExceeded,
        "fact revision limit exceeded: revision cannot advance beyond u64::MAX",
    )
}
