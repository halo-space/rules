use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flows::{Limits, Message, Outcome, Registry, Runner, error::Code};
use futures_util::StreamExt;
use pollster::block_on;
use serde_json::json;

const GRAPH: &str = r#"{"id":"input","entry":"start","nodes":[{"id":"start","kind":"echo"}]}"#;

#[test]
fn invalid_graphs_fail_before_lookup() {
    for fragment in [r#"{"id":1,"\u0069d":2}"#, "1e+", r#""\ud800""#, "[0,]"] {
        let source = GRAPH.replace(
            r#""kind":"echo""#,
            &format!(r#""kind":"echo","config":{fragment}"#),
        );
        let error = Runner::build(source, &Registry::new()).unwrap_err();
        assert_eq!(error.code(), Code::InvalidJson);
        assert_eq!((error.node(), error.step()), (None, None));
    }
}

#[test]
fn initial_reservation_matches_preflight() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = Registry::new();
    let count = calls.clone();
    registry
        .bind("echo", [], move |_, message| {
            count.fetch_add(1, Ordering::Relaxed);
            Box::pin(async move { Ok(Outcome::Complete(message)) })
        })
        .unwrap();
    let message = Message::with_metadata(
        json!({"lines":[1, "💡", "\n"]}),
        BTreeMap::from([("request".into(), json!("\"a\\b"))]),
    );
    let bytes = serde_json::to_vec(&message).unwrap().len();
    for (pending, size, buffer, expected) in [
        (0, 0, 0, "pending branches"),
        (1, bytes - 1, bytes - 1, "message bytes"),
        (1, bytes, bytes - 1, "buffer bytes"),
    ] {
        let mut limits = Limits::default();
        limits.run.max_pending = pending;
        limits.run.max_message_bytes = size;
        limits.run.max_buffer_bytes = buffer;
        let runner = Runner::build_with(GRAPH, &registry, limits).unwrap();
        let error = block_on(runner.run(message.clone())).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.node(), Some("start"));
        assert_eq!(error.step(), Some(1));
        assert!(error.message().contains(expected));
        assert_eq!(runner.check(&message), Err(error.clone()));
        let small = Message::new(0);
        let mut checks = runner.check_batch([&message, &small]);
        assert_eq!(block_on(checks.next()), Some(Err(error)));
        assert_eq!(block_on(checks.next()).unwrap().is_ok(), pending == 1);
    }
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    for max in [bytes, bytes + 1] {
        let mut limits = Limits::default();
        limits.run.max_message_bytes = max;
        limits.run.max_buffer_bytes = max;
        let runner = Runner::build_with(GRAPH, &registry, limits).unwrap();
        runner.check(&message).unwrap();
        let output = block_on(runner.run(message.clone())).unwrap();
        assert_eq!(output.completions()[0].message(), &message);
    }
    assert_eq!(calls.load(Ordering::Relaxed), 2);
}
