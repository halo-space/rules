use futures_util::stream::{self, Stream, StreamExt};

use super::{Options, Runner, session::Session};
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
        let width = options.width(&self.plan.limits)?;
        Ok(stream::iter(messages)
            .map(move |message| {
                let options = options.clone();
                async move {
                    let context = Context::new();
                    Session::new(&self.plan, &context, &options)
                        .run(message, 1)
                        .await
                }
            })
            .buffered(width))
    }
}
