use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Error, depth, size};

/// Immutable business variables supplied to a Flow run.
///
/// Each value may contain up to 127 nested arrays or objects. Admission
/// checks the compact JSON size of the nonempty [map](Self::values) against
/// [`max_vars_bytes`](crate::limits::Run::max_vars_bytes) once per input.
/// Dropping unchecked variables is safe, even without polling the run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vars {
    #[serde(deserialize_with = "crate::fields::read")]
    variables: BTreeMap<String, Value>,
}

impl Vars {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            variables: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.variables.get(name)
    }

    #[must_use]
    pub const fn values(&self) -> &BTreeMap<String, Value> {
        &self.variables
    }

    pub(crate) fn check(&self, maximum: usize) -> Result<(), Error> {
        if self.variables.is_empty() {
            return Ok(());
        }
        for value in self.variables.values() {
            depth::check(value, "variable depth")?;
        }
        size::measure(&self.variables, maximum, "variable bytes")?;
        Ok(())
    }
}

impl Drop for Vars {
    fn drop(&mut self) {
        for value in self.variables.values_mut() {
            depth::discard(value);
        }
    }
}

impl From<BTreeMap<String, Value>> for Vars {
    fn from(values: BTreeMap<String, Value>) -> Self {
        Self { variables: values }
    }
}
