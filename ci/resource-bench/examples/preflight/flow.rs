use std::collections::BTreeMap;
use std::hint::black_box;

use flows::{Error, Message, Registry, Runner, Vars, run::Input};
use futures_util::TryStreamExt;
use pollster::block_on;
use serde_json::json;

use super::sample;

pub(super) fn run() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("work", [], |_, _| panic!("preflight invoked a component"))?;
    let runner = Runner::build(
        json!({"id":"batch","entry":"n","nodes":[{"id":"n","kind":"work"}]}),
        &registry,
    )?;

    sample("flow/empty", || {
        let empty: &[Message] = &[];
        block_on(runner.check_batch(empty).try_collect::<()>())
    });
    let messages: Vec<_> = (0..128)
        .map(|id| {
            Message::with_metadata("x".repeat(8192), BTreeMap::from([("id".into(), json!(id))]))
        })
        .collect();
    // Both directions start with the same cached message lengths.
    for message in &messages {
        runner.check(message)?;
    }
    sample("messages/clone", || {
        block_on(
            runner
                .check_batch(black_box(&messages).iter().cloned())
                .try_collect::<()>(),
        )
    });
    sample("messages/borrow", || {
        block_on(runner.check_batch(black_box(&messages)).try_collect::<()>())
    });

    let inputs: Vec<_> = messages
        .into_iter()
        .map(|message| {
            let vars = Vars::from(BTreeMap::from([("text".into(), json!("v".repeat(8192)))]));
            Input { vars, message }
        })
        .collect();
    sample("inputs/clone", || {
        block_on(
            runner
                .check_batch(black_box(&inputs).iter().cloned())
                .try_collect::<()>(),
        )
    });
    sample("inputs/borrow", || {
        block_on(runner.check_batch(black_box(&inputs)).try_collect::<()>())
    });
    Ok(())
}
