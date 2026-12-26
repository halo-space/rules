use super::Engine;
use crate::fact::{Check, Input};
use crate::{Decision, Error};

impl Engine {
    /// Checks independent inputs lazily in order without matching rules or
    /// executing actions.
    ///
    /// `check_batch(&facts)` checks each fact independently, while
    /// `check_batch(facts.chunks(n))` checks each slice as one group.
    /// Each requested item receives its own admission result. The input
    /// iterator is not pulled beyond the item requested by the consumer.
    pub fn check_batch<I>(&self, inputs: I) -> impl Iterator<Item = Result<(), Error>>
    where
        I: IntoIterator,
        I::Item: Check,
    {
        inputs.into_iter().map(move |facts| self.check(facts))
    }

    /// Evaluates independent inputs lazily in order, with fresh per-item limits.
    ///
    /// An item can be a single fact or a group of facts. Each error belongs to
    /// its item. Collect into a `Result<Vec<_>, _>` to stop on the first error.
    pub fn batch<I>(&self, inputs: I) -> impl Iterator<Item = Result<Decision, Error>>
    where
        I: IntoIterator,
        I::Item: Input,
    {
        inputs.into_iter().map(|facts| self.execute(facts))
    }
}
