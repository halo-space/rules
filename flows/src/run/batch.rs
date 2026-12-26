use futures_util::stream::{self, Stream, StreamExt};

use super::{
    Input, Options,
    session::{Mode, Session},
};
use crate::{Error, Output, Runner};

impl Runner {
    /// Checks independent messages lazily in order without calling components.
    ///
    /// Each requested item uses [`Self::check`], including the initial buffer
    /// reservation. The stream does not pull unrequested messages.
    pub fn check_batch(
        &self,
        inputs: impl IntoIterator<Item = impl Into<Input>>,
    ) -> impl Stream<Item = Result<(), Error>> {
        stream::iter(inputs).map(move |input| self.check(&input.into().message))
    }

    /// Runs messages or `(Vars, Message)` pairs in an ordered, bounded window.
    ///
    /// Concurrency applies across inputs. Each item has independent variables
    /// and serial branches. Dropping the stream drops unfinished work.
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
                let Input { vars, message } = input.into();
                let options = options.clone();
                async move {
                    Session::new(&self.plan, &vars, &options, Mode::Item(item))
                        .run(message)
                        .await
                }
            })
            .buffered(width))
    }
}
