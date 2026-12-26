use flows::{
    Emit, Limits, Message, Outcome, Registry, Route, Runner,
    error::{Code, Join},
    run::{Cancellation, Options},
};
use futures_util::{FutureExt, StreamExt};
use pollster::block_on;
use serde_json::json;

use super::{DEEP, MAX, arrays, depth_error, metadata, objects, options, single};

fn emit(route: &str, message: Message) -> Emit {
    Emit::new(Route::new(route).unwrap(), message)
}

fn send(message: Message) -> Outcome {
    Outcome::Emit(vec![emit("next", message)])
}

#[test]
fn completion_and_unhandled_routes_check_both_roots() {
    for finish in [Outcome::Complete as fn(Message) -> Outcome, send] {
        let runner = single(Limits::default(), move |input| {
            if input.payload() == 0 {
                finish(Message::new(objects(DEEP)))
            } else {
                finish(metadata(DEEP))
            }
        });
        for (id, resource) in [(0, "message depth"), (1, "metadata depth")] {
            let error = block_on(runner.run(Message::new(id))).unwrap_err();
            depth_error(&error, resource, "start", Some(1));
        }
    }
}

#[test]
fn failed_dispatch_releases_all_remaining_emissions() {
    for route in ["unknown", "next"] {
        let runner = single(Limits::default(), move |_| {
            Outcome::Emit(vec![
                emit("next", Message::new(1)),
                emit(route, Message::new(arrays(DEEP))),
                emit("next", metadata(DEEP)),
            ])
        });
        let error = block_on(runner.run(Message::new(0))).unwrap_err();
        if route == "unknown" {
            assert_eq!(error.code(), Code::UnsupportedRoute);
        } else {
            depth_error(&error, "message depth", "start", Some(1));
        }
    }
}

#[test]
fn cancellation_before_dispatch_releases_the_reply() {
    let token = Cancellation::new();
    let control = Options::new().with_cancellation(token.clone());
    let runner = single(Limits::default(), move |_| {
        token.cancel();
        send(metadata(DEEP))
    });
    let error = block_on(runner.run_with(Message::new(0), control)).unwrap_err();
    assert_eq!(error.code(), Code::Cancelled);
    assert_eq!(error.step(), Some(1));
}

#[test]
fn dropping_a_pending_batch_releases_component_and_unread_values() {
    let mut registry = Registry::new();
    registry
        .bind("wait", [], |_, _| {
            Box::pin(async {
                let reply = Outcome::Complete(metadata(DEEP));
                std::future::pending::<()>().await;
                Ok(reply)
            })
        })
        .unwrap();
    let runner = Runner::build(
        r#"{"id":"depth","entry":"start","nodes":[{"id":"start","kind":"wait"}]}"#,
        &registry,
    )
    .unwrap();
    let inputs = [Message::new(1), Message::new(arrays(DEEP))];
    let mut batch = runner.batch(inputs, Options::new()).unwrap();
    assert!(batch.next().now_or_never().is_none());
    drop(batch);
}

fn branches(call: impl Fn(&str, Message) -> Outcome + Send + Sync + 'static) -> Runner {
    let mut registry = Registry::new();
    registry
        .bind("send", ["next"], move |node, message| {
            let outcome = call(node.id(), message);
            Box::pin(async move { Ok(outcome) })
        })
        .unwrap();
    registry
        .bind("end", [], |_, message| {
            Box::pin(async move { Ok(Outcome::Complete(message)) })
        })
        .unwrap();
    let graph = json!({
        "id":"depth","entry":"split",
        "nodes":[
            {"id":"split","kind":"send"},
            {"id":"left","kind":"send"},
            {"id":"right","kind":"send"},
            {"id":"end","kind":"end","join":["left","right"]}
        ],
        "edges":[
            {"from":"split","to":"left","route":"next"},
            {"from":"split","to":"right","route":"next"},
            {"from":"left","to":"end","route":"next"},
            {"from":"right","to":"end","route":"next"}
        ]
    });
    Runner::build(graph.to_string(), &registry).unwrap()
}

#[test]
fn fan_out_checks_before_cloning() {
    let runner = branches(|node, _| {
        assert_eq!(node, "split");
        send(Message::new(arrays(DEEP)))
    });
    let error = block_on(runner.run(Message::new(0))).unwrap_err();
    depth_error(&error, "message depth", "split", Some(1));
}

#[test]
fn staged_and_serial_replies_keep_the_producer_location() {
    for complete in [true, false] {
        let runner = branches(move |node, message| match node {
            "right" if complete => Outcome::Complete(metadata(DEEP)),
            "right" => Outcome::Emit(vec![
                emit("next", metadata(DEEP)),
                emit("next", Message::new(arrays(DEEP))),
            ]),
            _ => send(message),
        });
        for width in [1, 2] {
            let error = block_on(runner.run_with(Message::new(0), options(width))).unwrap_err();
            depth_error(&error, "metadata depth", "right", Some(3));
            assert_eq!(error.join(), None);
        }
    }
}

#[test]
fn join_counts_the_new_array_and_preserves_metadata() {
    let runner = branches(|_, message| send(message));
    let input = |depth| Message::with_metadata(arrays(depth), [("id".into(), objects(MAX))].into());
    for width in [1, 2] {
        let output = block_on(runner.run_with(input(MAX - 1), options(width))).unwrap();
        let message = output.completions()[0].message();
        assert_eq!(
            message.payload(),
            &serde_json::Value::Array(vec![arrays(MAX - 1); 2])
        );
        assert_eq!(message.metadata()["id"], objects(MAX));
        let error = block_on(runner.run_with(input(MAX), options(width))).unwrap_err();
        depth_error(&error, "message depth", "end", None);
        assert_eq!(
            error.join(),
            Some(&Join::Input {
                node: "right".into(),
                step: 3
            })
        );
    }
}
