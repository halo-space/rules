use super::{Fact, FactHandle, Types};

/// Incremental handles keep their original index across retractions.
#[derive(Debug, Default)]
pub(crate) struct Slots {
    entries: Vec<Option<Stored>>,
    types: Types,
}

#[derive(Debug)]
pub(crate) struct Stored {
    pub(crate) fact: Fact,
    revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplaceError {
    Missing,
    RevisionOverflow,
}

impl Slots {
    pub(crate) fn insert(&mut self, fact: Fact) -> FactHandle {
        let handle = FactHandle(self.entries.len());
        self.types.push(&fact.fact_type, handle);
        self.entries.push(Some(Stored { fact, revision: 0 }));
        handle
    }

    pub(crate) fn fact(&self, handle: FactHandle) -> Option<&Fact> {
        Some(&self.entries.get(handle.0)?.as_ref()?.fact)
    }

    pub(crate) fn candidate_handles(&self, kind: &str) -> &[FactHandle] {
        self.types.get(kind)
    }

    pub(crate) fn replace(
        &mut self,
        handle: FactHandle,
        fact: Fact,
    ) -> Result<Stored, ReplaceError> {
        let current = self
            .entries
            .get_mut(handle.0)
            .and_then(Option::as_mut)
            .ok_or(ReplaceError::Missing)?;
        let revision = current
            .revision
            .checked_add(1)
            .ok_or(ReplaceError::RevisionOverflow)?;
        Ok(std::mem::replace(current, Stored { fact, revision }))
    }

    pub(crate) fn remove(&mut self, handle: FactHandle) -> Option<Stored> {
        let slot = self.entries.get_mut(handle.0)?;
        let kind = &slot.as_ref()?.fact.fact_type;
        self.types.remove(kind, handle)?;
        slot.take()
    }

    pub(crate) fn restore(&mut self, handle: FactHandle, stored: Stored) -> bool {
        let Some(slot @ None) = self.entries.get_mut(handle.0) else {
            return false;
        };
        if !self.types.restore(&stored.fact.fact_type, handle) {
            return false;
        }
        *slot = Some(stored);
        true
    }

    pub(crate) fn restore_replaced(&mut self, handle: FactHandle, stored: Stored) -> bool {
        let Some(Some(current)) = self.entries.get_mut(handle.0) else {
            return false;
        };
        if current.fact.fact_type != stored.fact.fact_type || current.fact.id != stored.fact.id {
            return false;
        }
        *current = stored;
        true
    }

    pub(crate) fn rollback_insert(&mut self, handle: FactHandle) -> bool {
        if handle.0.checked_add(1) != Some(self.entries.len()) || self.remove(handle).is_none() {
            return false;
        }
        self.entries.pop();
        true
    }

    #[cfg(test)]
    pub(crate) fn revision(&self, handle: FactHandle) -> Option<u64> {
        Some(self.entries.get(handle.0)?.as_ref()?.revision)
    }

    #[cfg(test)]
    pub(crate) fn set_revision(&mut self, handle: FactHandle, revision: u64) -> bool {
        let Some(Some(current)) = self.entries.get_mut(handle.0) else {
            return false;
        };
        current.revision = revision;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Fact, FactHandle, ReplaceError, Slots};
    use serde_json::json;

    #[test]
    fn lifecycle_preserves_handles_ordinals_and_revisions() {
        let mut memory = Slots::default();
        memory.insert(Fact::new("user", "user-1", json!({"active":false})));
        memory.insert(Fact::new("user", "user-2", json!({"active":true})));
        let first = FactHandle(0);
        let second = FactHandle(1);

        assert_eq!(memory.revision(first), Some(0));
        assert_eq!(
            memory
                .replace(
                    first,
                    Fact::new("user", "user-1", json!({ "active": true }))
                )
                .map(|stored| stored.fact.id),
            Ok("user-1".to_owned())
        );
        assert_eq!(memory.revision(first), Some(1));

        assert_eq!(
            memory.remove(first).map(|stored| stored.fact.id),
            Some("user-1".to_owned())
        );
        assert!(memory.fact(first).is_none());
        assert_eq!(memory.candidate_handles("user"), &[second]);

        let third = memory.insert(Fact::new("user", "user-3", json!({})));
        assert_eq!(third, FactHandle(2));
        assert_eq!(memory.candidate_handles("user"), &[second, third]);
    }

    #[test]
    fn revision_overflow_leaves_the_live_slot_unchanged() {
        let mut memory = Slots::default();
        memory.insert(Fact::new("user", "user-1", json!({ "active":false })));
        let handle = FactHandle(0);
        assert!(memory.set_revision(handle, u64::MAX));

        let result = memory.replace(
            handle,
            Fact::new("user", "user-1", json!({ "active":true })),
        );

        assert!(matches!(result, Err(ReplaceError::RevisionOverflow)));
        assert_eq!(memory.revision(handle), Some(u64::MAX));
        assert_eq!(
            memory.fact(handle).map(|fact| &fact.data["active"]),
            Some(&json!(false))
        );
        assert_eq!(memory.candidate_handles("user"), &[handle]);
    }
}
