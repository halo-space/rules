use std::collections::HashMap;

use crate::model::Fact;

#[derive(Debug)]
pub(crate) struct Memory {
    facts: Vec<Fact>,
    facts_by_type: HashMap<String, Vec<usize>>,
}

impl Memory {
    pub(crate) fn new(facts: Vec<Fact>) -> Self {
        let mut facts_by_type: HashMap<String, Vec<usize>> = HashMap::new();
        for (index, fact) in facts.iter().enumerate() {
            if let Some(indices) = facts_by_type.get_mut(&fact.fact_type) {
                indices.push(index);
            } else {
                facts_by_type.insert(fact.fact_type.clone(), vec![index]);
            }
        }

        Self {
            facts,
            facts_by_type,
        }
    }

    pub(crate) fn facts(&self) -> &[Fact] {
        &self.facts
    }

    pub(crate) fn fact_mut(&mut self, index: usize) -> Option<&mut Fact> {
        self.facts.get_mut(index)
    }

    pub(crate) fn candidate_indices(&self, fact_type: &str) -> &[usize] {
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

    use super::Memory;
    use crate::model::Fact;

    #[test]
    fn indexes_types_in_input_order() {
        let memory = Memory::new(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-1", json!({})),
            Fact::new("user", "user-2", json!({})),
            Fact::new("order", "order-2", json!({})),
        ]);

        assert_eq!(memory.candidate_indices("user"), &[0, 2]);
        assert_eq!(memory.candidate_indices("order"), &[1, 3]);
        assert!(memory.candidate_indices("product").is_empty());
    }
}
