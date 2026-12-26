use futures_util::stream::{FuturesUnordered, StreamExt};

use super::buffer::{Buffer, Work};
use super::invoke::Reply;
use super::session::Session;
use crate::limits::checked_add;
use crate::{Error, Outcome, limits::Run};

/// Poll admitted calls together. Hold the replies only within a separate
/// staging budget and restore logical order before the runner routes them.
pub(super) async fn run(
    session: &Session<'_>,
    buffer: &mut Buffer<'_>,
    first: Work,
    step: usize,
    count: usize,
) -> Result<Vec<Reply>, Error> {
    let mut pending = FuturesUnordered::new();
    let start = first.node;
    pending.push(session.invoke(first, step));
    for offset in 1..count {
        if let Some(work) = buffer.pop() {
            pending.push(session.invoke(work, step + offset));
        }
    }

    let limits = &session.plan.limits;
    let mut replies = Vec::with_capacity(count);
    let mut bytes = Some(0_usize);
    while let Some(mut reply) = pending.next().await {
        if let Ok(outcome) = &reply.result {
            match size(outcome, limits) {
                Ok(size) => {
                    bytes = bytes.and_then(|total| total.checked_add(size));
                    if bytes.is_none_or(|total| total > limits.max_buffer_bytes) {
                        continue;
                    }
                }
                Err(error) => reply.result = Err(error),
            }
        }
        replies.push(reply);
    }
    replies.sort_unstable_by_key(|reply| reply.step);
    if bytes.is_none_or(|total| total > limits.max_buffer_bytes) {
        // This is a group-wide failure. Report the first admitted step
        // independently of the order in which the futures completed.
        return Err(crate::error::limit(
            "staged bytes",
            limits.max_buffer_bytes,
            bytes.unwrap_or(usize::MAX),
        )
        .with_context(&session.plan.nodes[start].id, Some(step)));
    }
    Ok(replies)
}

fn size(outcome: &Outcome, limits: &Run) -> Result<usize, Error> {
    match outcome {
        Outcome::Complete(message) => message.size(limits.max_message_bytes),
        Outcome::Emit(emits) => emits.iter().try_fold(0, |bytes, emit| {
            checked_add(
                "staged bytes",
                bytes,
                emit.message().size(limits.max_message_bytes)?,
                usize::MAX,
            )
        }),
    }
}
