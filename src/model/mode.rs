#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    One,
    Exists,
    Not,
}

impl Mode {
    /// Whether a matching fact stays bound after its own condition.
    pub(crate) const fn binds(self) -> bool {
        match self {
            Self::One => true,
            Self::Exists | Self::Not => false,
        }
    }
}
