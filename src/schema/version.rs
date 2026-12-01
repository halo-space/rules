use serde::{Deserialize, Serialize};

/// Version of the external Rule IR schema.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Version(String);

impl Version {
    /// The only schema version currently accepted by the engine.
    pub const CURRENT: &'static str = "1.0";

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn is_current(&self) -> bool {
        self.0 == Self::CURRENT
    }
}
