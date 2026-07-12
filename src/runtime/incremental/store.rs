use std::collections::HashMap;

use crate::limits::Limits;

use super::super::memory::{FactHandle, Memory};
use super::derived::{Records, Usage};
use super::layout::Index;
#[cfg(test)]
use super::layout::PathId;

#[derive(Debug)]
pub(crate) struct State<'a> {
    pub(super) index: &'a Index,
    pub(super) memory: Memory,
    pub(super) identities: HashMap<(String, String), FactHandle>,
    pub(super) derived: Vec<Records>,
    pub(super) usage: Usage,
    pub(super) limits: Limits,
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
}
