use super::{Compiled, HitPolicy, compiled};

#[derive(Debug, Clone)]
pub(crate) struct Plan {
    id: String,
    version: Option<String>,
    hit_policy: HitPolicy,
    payloads: Vec<compiled::Payload>,
    rules: Vec<compiled::Rule>,
}

impl Plan {
    pub(crate) fn new(compiled: Compiled) -> Self {
        Self {
            id: compiled.id,
            version: compiled.version,
            hit_policy: compiled.hit_policy,
            payloads: compiled.payloads,
            rules: compiled.rules,
        }
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub(crate) const fn hit_policy(&self) -> HitPolicy {
        self.hit_policy
    }

    pub(crate) fn rules(&self) -> &[compiled::Rule] {
        &self.rules
    }

    pub(crate) fn payloads(&self) -> &[compiled::Payload] {
        &self.payloads
    }
}
