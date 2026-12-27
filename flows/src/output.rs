use crate::{Stats, record};

mod budget;
mod completion;

pub(crate) use budget::Budget;
pub use completion::Completion;

record::named! {
    /// A completed run. JSON requires exactly `id`, `stats` and `completions`.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Output {
        id: String,
        stats: Stats,
        completions: Vec<Completion>,
    }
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
