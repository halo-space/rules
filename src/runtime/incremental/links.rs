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
    #[cfg(test)]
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

    pub(super) fn remove_evaluation(&mut self, key: &Evaluation) -> Option<usize> {
        let handles = unique_handles(key.prefix.iter().copied().chain([key.candidate]));
        if handles.iter().any(|handle| {
            !self
                .evaluations
                .get(handle)
                .is_some_and(|keys| keys.contains(key))
        }) {
            return None;
        }
        for handle in &handles {
            let empty = self.evaluations.get_mut(handle).is_some_and(|keys| {
                keys.remove(key);
                keys.is_empty()
            });
            if empty {
                self.evaluations.remove(handle);
            }
        }

        self.count = self.count.checked_sub(handles.len())?;
        Some(handles.len())
    }

    pub(super) fn remove_frontier(
        &mut self,
        key: &Frontier,
        stopped_at: Option<FactHandle>,
    ) -> Option<usize> {
        let handles = unique_handles(key.prefix.iter().copied().chain(stopped_at));
        if handles.iter().any(|handle| {
            !self
                .frontiers
                .get(handle)
                .is_some_and(|keys| keys.contains(key))
        }) {
            return None;
        }
        for handle in &handles {
            let empty = self.frontiers.get_mut(handle).is_some_and(|keys| {
                keys.remove(key);
                keys.is_empty()
            });
            if empty {
                self.frontiers.remove(handle);
            }
        }
        self.count = self.count.checked_sub(handles.len())?;
        Some(handles.len())
    }

    pub(super) fn evaluation_keys(&self, handle: FactHandle) -> Option<Vec<Evaluation>> {
        self.evaluations
            .get(&handle)
            .map(|keys| keys.iter().cloned().collect())
    }

    pub(super) fn frontier_keys(&self, handle: FactHandle) -> Option<Vec<Frontier>> {
        self.frontiers
            .get(&handle)
            .map(|keys| keys.iter().cloned().collect())
    }
}

fn unique_handles(handles: impl Iterator<Item = FactHandle>) -> Vec<FactHandle> {
    handles.collect::<BTreeSet<_>>().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Dependencies;
    use crate::model::Fact;
    use crate::runtime::memory::Memory;

    use super::super::keys::Evaluation;

    #[test]
    fn count_overflow_does_not_mutate_the_index() {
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
        assert_eq!(dependencies.evaluations.len(), 0);
        assert_eq!(dependencies.frontiers.len(), 0);
        assert_eq!(dependencies.len(), usize::MAX);
    }
}
