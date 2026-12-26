use std::sync::Mutex;

use flows::{error::Code, run::Cancellation};
use pollster::block_on;
use serde_json::Value;

use super::*;

fn bytes(message: &Message) -> usize {
    serde_json::to_vec(message).unwrap().len()
}

fn emit(message: Message) -> Emit {
    Emit::new(Route::new("next").unwrap(), message)
}

fn deep() -> Value {
    (0..20_000).fold(Value::Null, |v, _| Value::Array(vec![v]))
}

fn overflow(error: &Error, max: usize, actual: usize) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((error.node(), error.step()), (Some("a"), Some(2)));
    assert_eq!(
        error.info().message(),
        format!("node 'a': resource limit 'staged bytes' exceeded: maximum {max}, actual {actual}")
    );
}

#[test]
fn valid_peers_count_even_after_failure_in_either_order() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_buffer_bytes = 100;
    for delayed in [2, 4] {
        let done = Arc::new(Mutex::new(Vec::new()));
        let calls = done.clone();
        let mut registry = Registry::new();
        registry.bind("work", ["next"], move |ctx, _| {
            let calls = calls.clone();
            Box::pin(async move {
                if ctx.step() == delayed {
                    pause().await;
                }
                calls.lock().unwrap().push(ctx.step());
                match ctx.step() {
                    2 => Err(Error::new(Code::ComponentExecution, "earlier")),
                    3 => Ok(Outcome::Emit(vec![emit(Message::new("x".repeat(80))); 3])),
                    _ => Ok(Outcome::Complete(Message::new(0))),
                }
            })
        })?;
        registry.bind("end", [], |_, _| panic!("no dispatch"))?;
        let runner = fan(registry, limits)?;
        let failure = block_on(runner.explain(Message::new(0), options(3))).unwrap_err();
        overflow(
            &failure.error,
            100,
            3 * bytes(&Message::new("x".repeat(80))) + bytes(&Message::new(0)),
        );
        assert_eq!(failure.steps.len(), 4);
        let steps = done.lock().unwrap();
        assert_eq!(steps.len(), 3);
        assert_eq!(steps.last(), Some(&delayed));
    }
    Ok(())
}

#[test]
fn invalid_tail_rejects_the_entire_reply() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_buffer_bytes = 100;
    limits.run.max_message_bytes = 90;
    for prior in [false, true] {
        let mut registry = Registry::new();
        registry.bind("work", ["next"], move |ctx, message| {
            Box::pin(async move {
                if ctx.step() == 2 && prior {
                    return Err(Error::new(Code::ComponentExecution, "first"));
                }
                if ctx.step() != 3 {
                    return Ok(Outcome::Complete(message));
                }
                let mut emits = vec![emit(Message::new("x".repeat(48))); 4];
                // Depth precedes the byte limit, even for a discarded prefix.
                emits.push(emit(Message::with_metadata(
                    "x".repeat(200),
                    [("deep".into(), deep())].into(),
                )));
                emits.push(emit(Message::new(deep())));
                Ok(Outcome::Emit(emits))
            })
        })?;
        registry.bind("end", [], |_, _| panic!("no dispatch"))?;
        let runner = fan(registry, limits)?;
        let error = block_on(runner.run_with(Message::new(0), options(3))).unwrap_err();
        if prior {
            assert_eq!(error.code(), Code::ComponentExecution);
            assert_eq!((error.node(), error.step()), (Some("a"), Some(2)));
        } else {
            assert!(error.message().contains("metadata depth"));
            assert_eq!((error.node(), error.step()), (Some("b"), Some(3)));
        }
    }
    Ok(())
}

#[test]
fn overflow_excludes_late_invalid_replies_and_settles_cancellation() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_buffer_bytes = 100;
    limits.run.max_message_bytes = 90;
    let token = Cancellation::new();
    let cancel = token.clone();
    let mut registry = Registry::new();
    registry.bind("work", ["next"], move |ctx, _| {
        let cancel = cancel.clone();
        Box::pin(async move {
            let mut emits = vec![emit(Message::new("x".repeat(40))); 3];
            match ctx.step() {
                2 => (),
                3 => emits.push(emit(Message::new("x".repeat(200)))),
                _ => {
                    pause().await;
                    cancel.cancel();
                    emits.push(emit(Message::new(deep())));
                    emits.push(emit(Message::with_metadata(
                        0,
                        [("late".into(), deep())].into(),
                    )));
                }
            }
            Ok(Outcome::Emit(emits))
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no dispatch"))?;
    let runner = fan(registry, limits)?;
    let error =
        block_on(runner.run_with(Message::new(0), options(3).with_cancellation(token.clone())))
            .unwrap_err();
    assert!(token.is_cancelled());
    overflow(&error, 100, 3 * bytes(&Message::new("x".repeat(40))));
    Ok(())
}

#[test]
fn equality_is_allowed_and_one_extra_byte_fails_before_routing() -> Result<(), Error> {
    let build = |limits| {
        let mut registry = Registry::new();
        registry.bind("work", ["next"], |_, message| {
            Box::pin(async move { Ok(Outcome::Emit(vec![emit(message); 3])) })
        })?;
        registry.bind("end", [], |_, message| {
            Box::pin(async move { Ok(Outcome::Complete(message)) })
        })?;
        fan(registry, limits)
    };
    let input = Message::with_metadata("界\\", [("a".into(), json!([1, 2]))].into());
    let size = 9 * bytes(&input);
    let mut limits = Limits::default();
    limits.run.max_buffer_bytes = size;
    let runner = build(limits)?;
    runner.check(&input)?;
    let output = block_on(runner.run_with(input.clone(), options(3)))?;
    assert_eq!(output.completions().len(), 9);
    assert_eq!(output.stats().emits, 10);
    limits.run.max_buffer_bytes = size - 1;
    let runner = build(limits)?;
    let error = block_on(runner.run_with(input, options(3))).unwrap_err();
    overflow(&error, size - 1, size);
    Ok(())
}
