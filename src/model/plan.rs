use super::{Compiled, Policy, compiled};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug)]
pub(crate) struct Plan {
    id: String,
    version: Option<String>,
    policy: Policy,
    uniform_rank: bool,
    payload_bytes: usize,
    payloads: HashMap<String, Value>,
    declarations: Vec<crate::model::deps::Binding>,
    patterns: usize,
    rules: Vec<compiled::Rule>,
    disabled: Vec<compiled::Disabled>,
}

impl Plan {
    pub(crate) fn new(compiled: Compiled) -> Self {
        Self {
            id: compiled.id,
            version: compiled.version,
            policy: compiled.policy,
            uniform_rank: compiled
                .rules
                .windows(2)
                .all(|pair| pair[0].rank == pair[1].rank),
            payload_bytes: compiled.payloads.bytes,
            payloads: compiled.payloads.values,
            declarations: compiled.payloads.declarations,
            patterns: compiled.rules.iter().map(|rule| rule.when.len()).sum(),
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

    pub(crate) const fn uniform_rank(&self) -> bool {
        self.uniform_rank
    }

    /// Enabled declarations, including stages skipped by short-circuiting.
    pub(crate) const fn patterns(&self) -> usize {
        self.patterns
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

    pub(crate) fn payloads(&self) -> &HashMap<String, Value> {
        &self.payloads
    }
}
