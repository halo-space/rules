use super::{Compiled, CompiledRule, HitPolicy};

#[derive(Debug, Clone)]
pub(crate) struct Plan {
    id: String,
    version: Option<String>,
    hit_policy: HitPolicy,
    rules: Vec<CompiledRule>,
}

impl Plan {
    pub(crate) fn new(compiled: Compiled) -> Self {
        Self {
            id: compiled.id,
            version: compiled.version,
            hit_policy: compiled.hit_policy,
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

    pub(crate) fn rules(&self) -> &[CompiledRule] {
        &self.rules
    }
}
