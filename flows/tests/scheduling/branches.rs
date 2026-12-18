use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use flows::{Context, error::Code, run::Cancellation};
use pollster::block_on;

use super::*;

#[test]
fn out_of_order_branches_dispatch_in_fifo_order() -> Result<(), Error> {
    let serial = Arc::new(Probe::default());
    let expected = block_on(fan(serial.registry()?, Limits::default())?.run(Message::new(1)))?;
    assert_eq!(serial.peak(), 1);
    assert_eq!(serial.done(), [2, 3, 4]);

    let probe = Arc::new(Probe::default());
    let runner = fan(probe.registry()?, Limits::default())?;
    let output = block_on(runner.run_with_options(Context::new(), Message::new(1), options(2)))?;
    assert_eq!(probe.peak(), 2);
    assert_eq!(probe.done(), [3, 2, 4]);
    assert_eq!(output, expected);
    assert_eq!(output.steps(), 7);
    assert_eq!(
        output.completions()[0].message().payload(),
        &json!(["a", 2, 1])
    );
    Ok(())
}

#[test]
fn admitted_peers_settle_and_the_first_logical_error_wins() -> Result<(), Error> {
    let mut registry = Registry::new();
    let probe = Arc::new(Probe::default());
    let calls = probe.clone();
    registry.bind("work", ["next"], move |ctx, _| {
        let calls = calls.clone();
        Box::pin(async move {
            calls.visit(ctx.step()).await;
            Err(Error::new(Code::ComponentExecution, "failed"))
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream work"))?;
    let runner = fan(registry, Limits::default())?;
    let error = block_on(runner.run_with_options(Context::new(), Message::new(1), options(2)))
        .expect_err("both failed");
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(2));
    assert_eq!(probe.done(), [3, 2]);
    Ok(())
}

#[test]
fn cancellation_before_a_peer_starts_prevents_its_call_and_dispatch() -> Result<(), Error> {
    let token = Cancellation::new();
    let cancel = token.clone();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut registry = Registry::new();
    registry.bind("work", ["next"], move |_, message| {
        count.fetch_add(1, Ordering::SeqCst);
        cancel.cancel();
        Box::pin(async move { send(message) })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream work"))?;
    let runner = fan(registry, Limits::default())?;
    let error = block_on(runner.run_with_options(
        Context::new(),
        Message::new(1),
        options(3).with_cancellation(token),
    ))
    .expect_err("cancelled");
    assert_eq!(error.code(), Code::Cancelled);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(error.node(), Some("a"));
    Ok(())
}

#[test]
fn admission_checks_width_deadline_and_remaining_steps() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let limits = Limits {
        max_steps: 3,
        max_concurrency: 3,
        ..Limits::default()
    };
    let runner = fan(probe.registry()?, limits)?;
    let run = |options| {
        block_on(runner.run_with_options(Context::new(), Message::new(1), options))
            .expect_err("blocked")
    };
    let error = run(options(4));
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), None);
    let error = run(options(2).with_deadline(Instant::now()));
    assert_eq!(error.code(), Code::DeadlineExceeded);
    assert_eq!(error.node(), Some("start"));
    assert_eq!(probe.done(), Vec::<usize>::new());
    let error = run(options(3));
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("c"));
    assert_eq!(error.step(), Some(4));
    assert_eq!(probe.done(), [3, 2]);
    Ok(())
}

#[test]
fn staging_budget_is_checked_before_any_dispatch() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let bytes = serde_json::to_vec(&Message::new(1))
        .expect("valid input")
        .len();
    let limits = Limits {
        max_buffer_bytes: 3 * bytes,
        ..Limits::default()
    };
    let runner = fan(probe.registry()?, limits)?;
    let error = block_on(runner.run_with_options(Context::new(), Message::new(1), options(3)))
        .expect_err("group too large");
    assert!(error.message().contains("staged bytes"));
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(2));
    assert_eq!(probe.done().len(), 3);
    Ok(())
}

#[test]
fn later_inputs_remain_charged_until_fifo_dispatch() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("work", ["next"], |ctx, _| {
        Box::pin(async move {
            if ctx.step() == 2 {
                send(Message::new("123456"))
            } else {
                send(Message::new(0))
            }
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream work"))?;
    let input = Message::new("12345");
    let bytes = serde_json::to_vec(&input).expect("valid input").len();
    let limits = Limits {
        max_buffer_bytes: 3 * bytes,
        ..Limits::default()
    };
    let runner = fan(registry, limits)?;
    let serial = block_on(runner.run(input.clone())).expect_err("one extra byte");
    let parallel = block_on(runner.run_with_options(Context::new(), input, options(3)))
        .expect_err("one extra byte");
    assert_eq!(serial, parallel);
    assert_eq!(parallel.node(), Some("a"));
    assert!(parallel.message().contains("buffer bytes"));
    Ok(())
}

#[test]
fn combined_staging_overflow_precedes_an_individual_error() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("work", ["next"], |ctx, _| {
        Box::pin(async move {
            if ctx.step() == 2 {
                return Err(Error::new(Code::ComponentExecution, "failed"));
            }
            send(Message::new("x".repeat(32)))
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream work"))?;
    let limits = Limits {
        max_buffer_bytes: 100,
        ..Limits::default()
    };
    let runner = fan(registry, limits)?;
    let error = block_on(runner.run_with_options(Context::new(), Message::new(1), options(3)))
        .expect_err("overflow");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("a"));
    assert!(error.message().contains("staged bytes"));
    Ok(())
}

#[test]
fn fast_success_does_not_admit_more_calls_before_a_slow_failure() -> Result<(), Error> {
    let starts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let calls = starts.clone();
    let mut registry = Registry::new();
    registry.bind("work", ["next"], move |ctx, message| {
        calls.lock().expect("start log").push(ctx.step());
        Box::pin(async move {
            if ctx.step() == 3 {
                pause().await;
                return Err(Error::new(Code::ComponentExecution, "slow failure"));
            }
            send(message)
        })
    })?;
    registry.bind("end", [], |_, _| panic!("downstream must not start"))?;
    let runner = fan(registry, Limits::default())?;
    let error = block_on(runner.run_with_options(Context::new(), Message::new(1), options(2)))
        .expect_err("group must fail");
    assert_eq!((error.node(), error.step()), (Some("b"), Some(3)));
    assert_eq!(*starts.lock().expect("start log"), [2, 3]);
    Ok(())
}
