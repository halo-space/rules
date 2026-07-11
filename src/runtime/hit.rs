use std::collections::HashMap;

use super::memory::FactHandle;

pub(crate) type Bindings = HashMap<String, FactHandle>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hit {
    pub rule_index: usize,
    pub rule_id: String,
    pub salience: i32,
    pub sequence: usize,
    pub binding_sequence: usize,
    pub bindings: Bindings,
}
