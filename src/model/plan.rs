use super::Compiled;

#[derive(Debug, Clone)]
pub(crate) struct Plan {
    compiled: Compiled,
}

impl Plan {
    pub(crate) const fn new(compiled: Compiled) -> Self {
        Self { compiled }
    }

    pub(crate) fn id(&self) -> &str {
        &self.compiled.id
    }

    pub(crate) fn version(&self) -> Option<&str> {
        self.compiled.version.as_deref()
    }

    pub(crate) const fn compiled(&self) -> &Compiled {
        &self.compiled
    }
}
