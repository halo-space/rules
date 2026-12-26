//! Measure one lazy batch window, including input construction and prefetch.
use std::cell::Cell;
use std::collections::BTreeMap;
use std::future::pending;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use flows::{Limits, Message, Outcome, Registry, Runner, Vars, error::Code, run::Options};
use futures_util::Stream;
use serde_json::Value;

#[path = "../src/meter.rs"]
mod meter;

fn table(keys: usize, bytes: usize) -> Vars {
    // Each string entry costs 12 bytes before its content, including a comma.
    // Shorten the first value by one for the two braces minus the last comma.
    let len = bytes / keys - 12;
    Vars::from(
        (0..keys)
            .map(|i| {
                (
                    format!("k{i:05}"),
                    Value::String("x".repeat(len - usize::from(i == 0))),
                )
            })
            .collect::<BTreeMap<_, _>>(),
    )
}

fn sample(keys: usize, bytes: usize, width: usize) {
    let mut registry = Registry::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    registry
        .bind("hold", [], move |_, message| {
            count.fetch_add(1, Ordering::Relaxed);
            Box::pin(async move {
                pending::<()>().await;
                Ok(Outcome::Complete(message))
            })
        })
        .unwrap();
    let mut limits = Limits::default();
    let message_bytes = serde_json::to_vec(&Message::new(1)).unwrap().len();
    limits.run.max_message_bytes = message_bytes;
    limits.run.max_buffer_bytes = message_bytes;
    let runner = Runner::build_with(
        r#"{"id":"probe","entry":"start","nodes":[{"id":"start","kind":"hold"}]}"#,
        &registry,
        limits,
    )
    .unwrap();
    let pulled = Cell::new(0);
    let inputs = (0..width * 2).map(|_| {
        pulled.set(pulled.get() + 1);
        (table(keys, bytes), Message::new(1))
    });
    let options = Options::new().with_concurrency(width.try_into().unwrap());
    meter::reset();
    let mut batch = pin!(runner.batch(inputs, options).unwrap());
    let poll = batch
        .as_mut()
        .poll_next(&mut Context::from_waker(Waker::noop()));
    let alloc = meter::snapshot();
    let started = calls.load(Ordering::Relaxed);
    assert_eq!(pulled.get(), width);
    assert_eq!(poll.is_pending(), bytes <= runner.limits().max_vars_bytes);
    match poll {
        Poll::Pending => assert_eq!(started, width),
        Poll::Ready(Some(Err(error))) => {
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert!(error.message().contains("variable bytes"));
            assert_eq!(started, 0);
        }
        _ => panic!("unexpected output"),
    }
    println!(
        "{keys}\t{bytes}\t{width}\t{started}\t{}",
        serde_json::to_string(&alloc).unwrap()
    );
}

fn main() {
    println!("keys\tbytes\twidth\tstarted\talloc");
    for (keys, kib) in [(4096, 256), (4096, 1024), (4096, 4096), (65536, 1024)] {
        let bytes = kib * 1024;
        assert_eq!(
            serde_json::to_vec(table(keys, bytes).values())
                .unwrap()
                .len(),
            bytes
        );
        for width in [1, 4, 16] {
            sample(keys, bytes, width);
        }
    }
}
