use std::collections::HashMap;

use crate::model::Fact;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct FactHandle(usize);

impl FactHandle {
    const fn new(ordinal: usize) -> Self {
        Self(ordinal)
    }
}

#[derive(Debug)]
pub(crate) struct Memory {
    facts: Vec<Fact>,
    positions: HashMap<FactHandle, usize>,
    facts_by_type: HashMap<String, Vec<FactHandle>>,
}

impl Memory {
    pub(crate) fn new(facts: Vec<Fact>) -> Self {
        let mut memory = Self::empty();
        memory.facts.reserve(facts.len());
        memory.positions.reserve(facts.len());
        for fact in facts {
            memory.insert(fact);
        }
        memory
    }

    pub(crate) fn empty() -> Self {
        Self {
            facts: Vec::new(),
            positions: HashMap::new(),
            facts_by_type: HashMap::new(),
        }
    }

    pub(crate) fn insert(&mut self, fact: Fact) -> FactHandle {
        let index = self.facts.len();
        let handle = FactHandle::new(index);
        let fact_type = fact.fact_type.clone();

        self.facts.push(fact);
        self.positions.insert(handle, index);
        self.facts_by_type
            .entry(fact_type)
            .or_default()
            .push(handle);

        handle
    }

    pub(crate) fn fact(&self, handle: FactHandle) -> Option<&Fact> {
        self.positions
            .get(&handle)
            .and_then(|index| self.facts.get(*index))
    }

    pub(crate) fn fact_mut(&mut self, handle: FactHandle) -> Option<&mut Fact> {
        let index = *self.positions.get(&handle)?;
        self.facts.get_mut(index)
    }

    pub(crate) fn candidate_handles(&self, fact_type: &str) -> &[FactHandle] {
        self.facts_by_type
            .get(fact_type)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub(crate) fn into_facts(self) -> Vec<Fact> {
        self.facts
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{FactHandle, Memory};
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
        assert!(memory.candidate_handles("product").is_empty());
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
}
