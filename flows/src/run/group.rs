use futures_util::stream::{FuturesUnordered, StreamExt};

use super::buffer::{Buffer, Work};
use super::invoke::Reply;
use super::session::Session;
use crate::Error;

mod stage;
use stage::Stage;

/// Poll every admitted call to completion, even after dispatch becomes impossible.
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

    let mut stage = Stage::new(&session.plan.limits, count);
    while let Some(reply) = pending.next().await {
        stage.push(reply);
    }
    stage
        .finish()
        .map_err(|error| error.with_context(&session.plan.nodes[start].id, Some(step)))
}
