use std::collections::{BTreeSet, HashMap};

use super::super::memory::FactHandle;
use super::keys::{Evaluation, Frontier};

#[derive(Debug, Clone, Default)]
pub(super) struct Dependencies {
    evaluations: HashMap<FactHandle, BTreeSet<Evaluation>>,
    frontiers: HashMap<FactHandle, BTreeSet<Frontier>>,
    count: usize,
}

impl Dependencies {
    pub(super) const fn len(&self) -> usize {
        self.count
    }

    pub(super) fn additional_evaluation(&self, key: &Evaluation) -> usize {
        key.prefix
            .iter()
            .copied()
            .chain([key.candidate])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|handle| {
                !self
                    .evaluations
                    .get(handle)
                    .is_some_and(|keys| keys.contains(key))
            })
            .count()
    }

    pub(super) fn additional_frontier(
        &self,
        key: &Frontier,
        stopped_at: Option<FactHandle>,
    ) -> usize {
        key.prefix
            .iter()
            .copied()
            .chain(stopped_at)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|handle| {
                !self
                    .frontiers
                    .get(handle)
                    .is_some_and(|keys| keys.contains(key))
            })
            .count()
    }

    pub(super) fn record_evaluation(&mut self, key: &Evaluation) -> Option<usize> {
        let additional = self.additional_evaluation(key);
        let count = self.count.checked_add(additional)?;
        for handle in key.prefix.iter().copied().chain([key.candidate]) {
            self.evaluations
                .entry(handle)
                .or_default()
                .insert(key.clone());
        }
        self.count = count;
        Some(additional)
    }

    pub(super) fn record_frontier(
        &mut self,
        key: &Frontier,
        stopped_at: Option<FactHandle>,
    ) -> Option<usize> {
        let additional = self.additional_frontier(key, stopped_at);
        let count = self.count.checked_add(additional)?;
        for handle in key.prefix.iter().copied().chain(stopped_at) {
            self.frontiers
                .entry(handle)
                .or_default()
                .insert(key.clone());
        }
        self.count = count;
        Some(additional)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Dependencies;
    use crate::model::Fact;
    use crate::runtime::memory::Memory;

    use super::super::keys::Evaluation;

    #[test]
    fn link_count_overflow_does_not_mutate_the_index() {
        let mut memory = Memory::empty();
        let handle = memory.insert(Fact::new("order", "order-1", json!({})));
        let key = Evaluation {
            rule_index: 0,
            pattern_index: 0,
            prefix: Vec::new(),
            candidate: handle,
        };
        let mut dependencies = Dependencies {
            count: usize::MAX,
            ..Dependencies::default()
        };

        assert_eq!(dependencies.record_evaluation(&key), None);
        assert!(dependencies.evaluations.is_empty());
        assert!(dependencies.frontiers.is_empty());
        assert_eq!(dependencies.len(), usize::MAX);
    }
}
