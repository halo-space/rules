use crate::Fact;

mod types;
use types::Types;

#[cfg(any(test, feature = "internal-bench"))]
mod slots;
#[cfg(any(test, feature = "internal-bench"))]
pub(super) use slots::{ReplaceError, Slots, Stored};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct FactHandle(usize);

/// Input order is stable for the whole execution. Assignments only edit data.
#[derive(Debug)]
pub(crate) struct Memory {
    facts: Vec<Fact>,
    types: Types,
}

impl Memory {
    pub(crate) fn new(facts: Vec<Fact>) -> Self {
        let mut types = Types::default();
        for (index, fact) in facts.iter().enumerate() {
            types.push(&fact.fact_type, FactHandle(index));
        }
        Self { facts, types }
    }

    pub(crate) fn fact(&self, handle: FactHandle) -> Option<&Fact> {
        self.facts.get(handle.0)
    }

    pub(crate) fn fact_mut(&mut self, handle: FactHandle) -> Option<&mut Fact> {
        self.facts.get_mut(handle.0)
    }

    pub(crate) fn candidate_handles(&self, kind: &str) -> &[FactHandle] {
        self.types.get(kind)
    }

    pub(crate) fn into_facts(self) -> Vec<Fact> {
        self.facts
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{FactHandle, Memory};
    use crate::Fact;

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
            &[FactHandle(0), FactHandle(2)]
        );
        assert_eq!(
            memory.candidate_handles("order"),
            &[FactHandle(1), FactHandle(3)]
        );
        assert_eq!(memory.candidate_handles("product").len(), 0);
        assert_eq!(
            memory.fact(FactHandle(2)).map(|fact| fact.id.as_str()),
            Some("user-2")
        );

        memory
            .fact_mut(FactHandle(1))
            .expect("handle should resolve")
            .data["status"] = json!("updated");
        assert_eq!(
            memory.fact(FactHandle(1)).map(|fact| &fact.data["status"]),
            Some(&json!("updated"))
        );
    }

    #[test]
    fn slot_storage() {
        let facts: Vec<_> = (0..4096)
            .map(|i| Fact::new("order", i.to_string(), json!({})))
            .collect();
        let address = facts.as_ptr();
        let capacity = facts.capacity();
        let memory = Memory::new(facts);
        assert_eq!(memory.facts.as_ptr(), address);
        println!(
            "fact_size={} slots={} revisions=0",
            size_of::<Fact>(),
            capacity * size_of::<Fact>()
        );
        let output = memory.into_facts();
        assert_eq!(output.as_ptr(), address);
        assert_eq!(output.capacity(), capacity);
    }
}
