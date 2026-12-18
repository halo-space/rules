use futures_util::stream::{self, Stream, StreamExt};

use super::{
    Options, Runner,
    session::{Mode, Session},
};
use crate::{Context, Error, Message, Output};

impl Runner {
    /// Runs independent messages in an ordered, bounded window.
    ///
    /// The concurrency width applies across messages. Each item has a fresh
    /// empty business context and executes its branches serially. An item
    /// failure leaves later items available. Dropping the stream drops its
    /// unfinished futures without spawning background tasks.
    ///
    /// # Errors
    ///
    /// Returns an error for excessive concurrency. The stream yields a
    /// separate run result for each input, including cancellation errors.
    pub fn batch(
        &self,
        messages: impl IntoIterator<Item = Message>,
        options: Options,
    ) -> Result<impl Stream<Item = Result<Output, Error>>, Error> {
        self.batch_with(
            messages
                .into_iter()
                .map(|message| (Context::new(), message)),
            options,
        )
    }

    /// Runs independent context and message pairs in input order.
    ///
    /// Each item owns its context and runs serially. The concurrency window,
    /// cancellation token and deadline apply across the batch.
    ///
    /// # Errors
    ///
    /// Returns an error for excessive concurrency. The stream reports each
    /// item's execution error independently, just like [`Self::batch`].
    pub fn batch_with(
        &self,
        inputs: impl IntoIterator<Item = (Context, Message)>,
        options: Options,
    ) -> Result<impl Stream<Item = Result<Output, Error>>, Error> {
        let width = options
            .width(&self.plan.limits)
            .inspect_err(|error| options.failed(None, error))?;
        Ok(stream::iter(inputs)
            .enumerate()
            .map(move |(item, (context, message))| {
                let options = options.clone();
                async move {
                    Session::new(&self.plan, &context, &options, Mode::Item(item))
                        .run(message)
                        .await
                }
            })
            .buffered(width))
    }
}
