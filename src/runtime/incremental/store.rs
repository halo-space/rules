use std::collections::HashMap;

use serde_json::Value;

use crate::limits::Limits;

use super::super::memory::{FactHandle, Memory};
use super::derived::{RecordLog, Records, Usage};
use super::layout::{Index, PathId};
use super::lookup::{LookupIndex, LookupSlot};

#[derive(Debug)]
pub(crate) struct State<'a> {
    pub(super) index: &'a Index,
    pub(super) memory: Memory,
    pub(super) identities: HashMap<(String, String), FactHandle>,
    pub(super) derived: Vec<Records>,
    pub(super) usage: Usage,
    pub(super) limits: Limits,
    pub(super) lookups: HashMap<(PathId, usize), LookupSlot>,
    pub(super) payloads: HashMap<String, Value>,
    pub(super) record_log: Option<RecordLog>,
    #[cfg(test)]
    pub(super) rebuilds: Vec<usize>,
}

impl<'a> State<'a> {
    pub(super) fn empty(index: &'a Index, limits: Limits) -> Self {
        Self {
            index,
            memory: Memory::empty(),
            identities: HashMap::new(),
            derived: (0..index.paths.len()).map(|_| Records::default()).collect(),
            usage: Usage::default(),
            limits,
            lookups: HashMap::new(),
            payloads: HashMap::new(),
            record_log: None,
            #[cfg(test)]
            rebuilds: vec![0; index.paths.len()],
        }
    }

    #[cfg(test)]
    pub(super) fn evaluation_count(&self) -> usize {
        self.usage_counts().0
    }

    #[cfg(test)]
    pub(super) fn rebuild_count(&self, path: PathId) -> usize {
        self.rebuilds[path.0]
    }

    #[cfg(test)]
    pub(super) fn revision(&self, fact_type: &str, id: &str) -> Option<u64> {
        let handle = self
            .identities
            .get(&(fact_type.to_owned(), id.to_owned()))?;
        self.memory.revision(*handle)
    }

    #[cfg(test)]
    pub(super) fn set_revision(&mut self, fact_type: &str, id: &str, revision: u64) -> bool {
        let Some(handle) = self
            .identities
            .get(&(fact_type.to_owned(), id.to_owned()))
            .copied()
        else {
            return false;
        };
        self.memory.set_revision(handle, revision)
    }

    pub(super) fn lookup_candidates(
        &mut self,
        path_id: PathId,
        pattern_index: usize,
        prefix: &[FactHandle],
    ) -> Option<Vec<FactHandle>> {
        let key = (path_id, pattern_index);
        if !self.lookups.contains_key(&key) {
            let path = &self.index.paths[path_id.0];
            let candidates = self
                .memory
                .candidate_handles(&path.patterns[pattern_index].fact_type);
            let slot = LookupIndex::build(path, pattern_index, candidates, &self.memory)
                .map_or(LookupSlot::Disabled, LookupSlot::Ready);
            self.lookups.insert(key, slot);
        }
        let path = &self.index.paths[path_id.0];
        match self.lookups.get(&key)? {
            LookupSlot::Ready(index) => index
                .candidates(path, pattern_index, prefix, &self.memory)
                .map(<[FactHandle]>::to_vec),
            LookupSlot::Disabled => None,
        }
    }

    pub(super) fn lookup_candidates_ref(
        &self,
        path_id: PathId,
        pattern_index: usize,
        prefix: &[FactHandle],
    ) -> Option<Vec<FactHandle>> {
        let path = &self.index.paths[path_id.0];
        match self.lookups.get(&(path_id, pattern_index))? {
            LookupSlot::Ready(index) => index
                .candidates(path, pattern_index, prefix, &self.memory)
                .map(<[FactHandle]>::to_vec),
            LookupSlot::Disabled => None,
        }
    }
}
