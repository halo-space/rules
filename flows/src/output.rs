use crate::Stats;
use serde::{Deserialize, Serialize};

mod budget;
mod completion;

pub(crate) use budget::Budget;
pub use completion::Completion;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    id: String,
    stats: Stats,
    completions: Vec<Completion>,
}

impl Output {
    pub(crate) const fn new(id: String, stats: Stats, completions: Vec<Completion>) -> Self {
        Self {
            id,
            stats,
            completions,
        }
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub const fn stats(&self) -> &Stats {
        &self.stats
    }

    #[must_use]
    pub fn completions(&self) -> &[Completion] {
        &self.completions
    }
}
