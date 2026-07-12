use super::super::memory::FactHandle;
use super::topology::Path;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct Evaluation {
    pub(super) rule_index: usize,
    pub(super) pattern_index: usize,
    pub(super) prefix: Vec<FactHandle>,
    pub(super) candidate: FactHandle,
}

impl Evaluation {
    pub(super) fn new(
        path: &Path,
        pattern_index: usize,
        prefix: &[FactHandle],
        candidate: FactHandle,
    ) -> Self {
        Self {
            rule_index: path.terminal.rule_index,
            pattern_index,
            prefix: prefix.to_vec(),
            candidate,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct Frontier {
    pub(super) rule_index: usize,
    pub(super) pattern_index: usize,
    pub(super) prefix: Vec<FactHandle>,
}

impl Frontier {
    pub(super) fn new(path: &Path, pattern_index: usize, prefix: &[FactHandle]) -> Self {
        Self {
            rule_index: path.terminal.rule_index,
            pattern_index,
            prefix: prefix.to_vec(),
        }
    }
}
