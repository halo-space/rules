use futures_util::stream::{self, Stream, StreamExt};

use super::{
    Input, Options,
    session::{self, Mode},
};
use crate::{Error, Output, Runner};

impl Runner {
    /// Checks inputs lazily in order without calling components.
    ///
    /// The stream takes ownership of each requested item and calls [`Self::check`] on it.
    pub fn check_batch(
        &self,
        inputs: impl IntoIterator<Item = impl Into<Input>>,
    ) -> impl Stream<Item = Result<(), Error>> {
        stream::iter(inputs).map(move |input| {
            let input: Input = input.into();
            self.check(&input)
        })
    }

    /// Runs messages or `(Vars, Message)` pairs in an ordered, bounded window.
    ///
    /// Concurrency applies across inputs. Each item has independent variables
    /// and serial branches. Each pulled item is checked before the next is
    /// requested. Only its error is retained if admission fails. Dropping the
    /// stream drops unfinished work.
    ///
    /// # Errors
    ///
    /// Excessive width fails before the iterator is opened. The stream yields
    /// each input's result independently, including cancellation errors.
    pub fn batch(
        &self,
        inputs: impl IntoIterator<Item = impl Into<Input>>,
        options: Options,
    ) -> Result<impl Stream<Item = Result<Output, Error>>, Error> {
        let width = options
            .width(&self.plan.limits)
            .inspect_err(|error| options.failed(None, error))?;
        Ok(stream::iter(inputs)
            .enumerate()
            .map(move |(item, input)| {
                session::run(&self.plan, input.into(), options.clone(), Mode::Item(item))
            })
            .buffered(width))
    }
}
