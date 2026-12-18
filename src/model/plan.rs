use super::{Compiled, Policy, compiled};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub(crate) struct Plan {
    id: String,
    version: Option<String>,
    policy: Policy,
    payload_bytes: usize,
    payloads: Arc<HashMap<String, Value>>,
    declarations: Vec<crate::model::deps::Binding>,
    rules: Vec<compiled::Rule>,
    disabled: Vec<compiled::Disabled>,
}

impl Plan {
    pub(crate) fn new(compiled: Compiled) -> Self {
        Self {
            id: compiled.id,
            version: compiled.version,
            policy: compiled.policy,
            payload_bytes: compiled.payloads.bytes,
            payloads: Arc::new(compiled.payloads.values),
            declarations: compiled.payloads.declarations,
            rules: compiled.rules,
            disabled: compiled.disabled,
        }
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub(crate) const fn policy(&self) -> Policy {
        self.policy
    }

    pub(crate) fn rules(&self) -> &[compiled::Rule] {
        &self.rules
    }

    pub(crate) fn declarations(&self) -> &[crate::model::deps::Binding] {
        &self.declarations
    }

    pub(crate) fn disabled(&self) -> &[compiled::Disabled] {
        &self.disabled
    }

    pub(crate) const fn payload_bytes(&self) -> usize {
        self.payload_bytes
    }

    pub(crate) fn payloads(&self) -> &Arc<HashMap<String, Value>> {
        &self.payloads
    }
}
