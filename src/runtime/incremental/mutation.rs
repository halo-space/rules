use std::collections::BTreeSet;

use crate::error::{Error, ErrorCode};
use crate::limits::resource_limit_error;
use crate::model::Fact;

use super::super::input::{validate_fact, validate_fact_bytes};
use super::super::memory::{FactHandle, ReplaceError, Stored};
use super::derived::Checkpoint;
use super::layout::PathId;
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
        state.payloads = super::super::evaluate_payloads(&index.payloads)?;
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
        self.rebuild_or_rollback(&paths, previous, Undo::Insert { identity, handle })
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
        self.rebuild_or_rollback(&paths, previous_records, Undo::Update { handle, previous })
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
        self.rebuild_or_rollback(
            &paths,
            previous_records,
            Undo::Retract {
                identity,
                handle,
                previous,
            },
        )
    }

    fn rebuild_or_rollback(
        &mut self,
        paths: &BTreeSet<PathId>,
        previous: Checkpoint,
        undo: Undo,
    ) -> Result<(), Error> {
        self.invalidate_lookups(paths);
        if let Err(error) = self.rebuild_paths(paths) {
            let _discarded = self.swap_records(previous)?;
            self.rollback(undo)?;
            self.invalidate_lookups(paths);
            return Err(error);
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
