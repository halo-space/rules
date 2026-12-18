use std::collections::HashMap;

use serde_json::Value;

use crate::model::deps::Binding;

/// Evaluated values plus the dependencies lost when their expressions are folded.
#[derive(Debug, Clone)]
pub(crate) struct Payloads {
    pub bytes: usize,
    pub values: HashMap<String, Value>,
    pub declarations: Vec<Binding>,
}
