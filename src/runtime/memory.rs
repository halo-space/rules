use std::collections::HashMap;

use crate::model::Fact;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct FactHandle(usize);

impl FactHandle {
    const fn new(ordinal: usize) -> Self {
        Self(ordinal)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Memory {
    facts: Vec<Option<Fact>>,
    revisions: Vec<u64>,
    facts_by_type: HashMap<String, Vec<FactHandle>>,
}

#[cfg(any(test, feature = "internal-bench"))]
#[derive(Debug)]
pub(crate) struct Stored {
    pub(crate) fact: Fact,
    revision: u64,
}

#[cfg(any(test, feature = "internal-bench"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplaceError {
    Missing,
    RevisionOverflow,
}

impl Memory {
    pub(crate) fn new(facts: Vec<Fact>) -> Self {
        let mut memory = Self::empty();
        memory.facts.reserve(facts.len());
        memory.revisions.reserve(facts.len());
        for fact in facts {
            memory.insert(fact);
        }
        memory
    }

    pub(crate) fn empty() -> Self {
        Self {
            facts: Vec::new(),
            revisions: Vec::new(),
            facts_by_type: HashMap::new(),
        }
    }

    pub(crate) fn insert(&mut self, fact: Fact) -> FactHandle {
        let index = self.facts.len();
        let handle = FactHandle::new(index);
        let fact_type = fact.fact_type.clone();

        self.facts.push(Some(fact));
        self.revisions.push(0);
        self.facts_by_type
            .entry(fact_type)
            .or_default()
            .push(handle);

        handle
    }

    pub(crate) fn fact(&self, handle: FactHandle) -> Option<&Fact> {
        self.facts.get(handle.0).and_then(Option::as_ref)
    }

    pub(crate) fn fact_mut(&mut self, handle: FactHandle) -> Option<&mut Fact> {
        self.facts.get_mut(handle.0).and_then(Option::as_mut)
    }

    #[cfg(test)]
    pub(crate) fn revision(&self, handle: FactHandle) -> Option<u64> {
        self.fact(handle)?;
        self.revisions.get(handle.0).copied()
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(crate) fn replace(
        &mut self,
        handle: FactHandle,
        fact: Fact,
    ) -> Result<Stored, ReplaceError> {
        if self.facts.get(handle.0).and_then(Option::as_ref).is_none() {
            return Err(ReplaceError::Missing);
        }
        let previous_revision = *self.revisions.get(handle.0).ok_or(ReplaceError::Missing)?;
        let revision = previous_revision
            .checked_add(1)
            .ok_or(ReplaceError::RevisionOverflow)?;
        let slot = &mut self.facts[handle.0];
        let previous = slot.take().ok_or(ReplaceError::Missing)?;
        *slot = Some(fact);
        self.revisions[handle.0] = revision;
        Ok(Stored {
            fact: previous,
            revision: previous_revision,
        })
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(crate) fn remove(&mut self, handle: FactHandle) -> Option<Stored> {
        let revision = *self.revisions.get(handle.0)?;
        let fact = self.facts.get_mut(handle.0)?.take()?;
        if let Some(handles) = self.facts_by_type.get_mut(&fact.fact_type) {
            handles.retain(|candidate| *candidate != handle);
            if handles.is_empty() {
                self.facts_by_type.remove(&fact.fact_type);
            }
        }
        Some(Stored { fact, revision })
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(crate) fn restore(&mut self, handle: FactHandle, stored: Stored) -> bool {
        let Some(slot) = self.facts.get_mut(handle.0) else {
            return false;
        };
        if slot.is_some() || self.revisions.get(handle.0).is_none() {
            return false;
        }
        let handles = self
            .facts_by_type
            .entry(stored.fact.fact_type.clone())
            .or_default();
        let Err(position) = handles.binary_search(&handle) else {
            return false;
        };
        handles.insert(position, handle);
        *slot = Some(stored.fact);
        self.revisions[handle.0] = stored.revision;
        true
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(crate) fn restore_replaced(&mut self, handle: FactHandle, stored: Stored) -> bool {
        let Some(slot) = self.facts.get_mut(handle.0) else {
            return false;
        };
        let Some(current) = slot.as_ref() else {
            return false;
        };
        if current.fact_type != stored.fact.fact_type || current.id != stored.fact.id {
            return false;
        }
        *slot = Some(stored.fact);
        self.revisions[handle.0] = stored.revision;
        true
    }

    #[cfg(any(test, feature = "internal-bench"))]
    pub(crate) fn rollback_insert(&mut self, handle: FactHandle) -> bool {
        if handle.0.checked_add(1) != Some(self.facts.len()) {
            return false;
        }
        let Some(Some(fact)) = self.facts.pop() else {
            return false;
        };
        self.revisions.pop();
        if let Some(handles) = self.facts_by_type.get_mut(&fact.fact_type) {
            handles.retain(|candidate| *candidate != handle);
            if handles.is_empty() {
                self.facts_by_type.remove(&fact.fact_type);
            }
        }
        true
    }

    #[cfg(test)]
    pub(crate) fn set_revision(&mut self, handle: FactHandle, revision: u64) -> bool {
        if self.fact(handle).is_none() {
            return false;
        }
        let Some(current) = self.revisions.get_mut(handle.0) else {
            return false;
        };
        *current = revision;
        true
    }

    pub(crate) fn candidate_handles(&self, fact_type: &str) -> &[FactHandle] {
        self.facts_by_type
            .get(fact_type)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub(crate) fn into_facts(self) -> Vec<Fact> {
        self.facts.into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{FactHandle, Memory, ReplaceError};
    use crate::model::Fact;

    #[test]
    fn indexes_and_resolves_handles_in_input_order() {
        let mut memory = Memory::new(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-1", json!({})),
            Fact::new("user", "user-2", json!({})),
            Fact::new("order", "order-2", json!({})),
        ]);

        assert_eq!(
            memory.candidate_handles("user"),
            &[FactHandle::new(0), FactHandle::new(2)]
        );
        assert_eq!(
            memory.candidate_handles("order"),
            &[FactHandle::new(1), FactHandle::new(3)]
        );
        assert_eq!(memory.candidate_handles("product").len(), 0);
        assert_eq!(
            memory.fact(FactHandle::new(2)).map(|fact| fact.id.as_str()),
            Some("user-2")
        );

        memory
            .fact_mut(FactHandle::new(1))
            .expect("handle should resolve")
            .data["status"] = json!("updated");
        assert_eq!(
            memory
                .fact(FactHandle::new(1))
                .map(|fact| &fact.data["status"]),
            Some(&json!("updated"))
        );
    }

    #[test]
    fn lifecycle_preserves_handles_ordinals_and_revisions() {
        let mut memory = Memory::new(vec![
            Fact::new("user", "user-1", json!({ "active": false })),
            Fact::new("user", "user-2", json!({ "active": true })),
        ]);
        let first = FactHandle::new(0);
        let second = FactHandle::new(1);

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
        assert_eq!(third, FactHandle::new(2));
        assert_eq!(memory.candidate_handles("user"), &[second, third]);
    }

    #[test]
    fn revision_overflow_leaves_the_live_slot_unchanged() {
        let mut memory = Memory::new(vec![Fact::new("user", "user-1", json!({ "active":false }))]);
        let handle = FactHandle::new(0);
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
