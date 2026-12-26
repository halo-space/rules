use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flows::{Limits, Message, Observer, Outcome, observer::Call, run::Options};
use futures_util::StreamExt;
use pollster::block_on;
use serde_json::{Value, json};

use super::{DEEP, MAX, arrays, depth_error, metadata, objects, options, single};

#[test]
fn each_root_has_its_own_ceiling() {
    let runner = single(Limits::default(), Outcome::Complete);
    let input = Message::with_metadata(arrays(MAX), [("id".into(), objects(MAX))].into());
    runner.check(&input).unwrap();
    let output = block_on(runner.run(input.clone())).unwrap();
    assert_eq!(output.completions()[0].message(), &input);
    let (payload, fields) = input.into_parts();
    assert_eq!(payload, arrays(MAX));
    assert_eq!(fields["id"], objects(MAX));

    let wire = json!({"payload":[1,{}],"metadata":{"id":"a"}});
    let decoded: Message = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(serde_json::to_value(decoded).unwrap(), wire);
}

#[test]
fn rejected_borrow_keeps_the_original_parts() {
    let runner = single(Limits::default(), Outcome::Complete);
    let message = Message::with_metadata(arrays(MAX + 1), [("id".into(), objects(MAX + 1))].into());
    let error = runner.check(&message).unwrap_err();
    depth_error(&error, "message depth", "start", Some(1));
    let (payload, fields) = message.into_parts();
    assert_eq!(payload, arrays(MAX + 1));
    assert_eq!(fields["id"], objects(MAX + 1));
}

struct Calls(AtomicUsize);

impl Observer for Calls {
    fn on_start(&self, _: Call<'_>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn borrowed_check_and_execution_reject_before_invocation() {
    let runner = single(Limits::default(), |_| panic!("unexpected call"));
    let calls = Arc::new(Calls(AtomicUsize::new(0)));
    for depth in [MAX + 1, DEEP] {
        for (input, resource) in [
            (Message::new(arrays(depth)), "message depth"),
            (metadata(depth), "metadata depth"),
        ] {
            let error = runner.check(&input).unwrap_err();
            depth_error(&error, resource, "start", Some(1));
            assert_eq!(runner.check(&input), Err(error.clone()));
            let next = Message::new(1);
            let checked = block_on(runner.check_batch([&input, &next]).collect::<Vec<_>>());
            assert_eq!(checked, [Err(error.clone()), Ok(())]);
            let control = Options::new().with_observer(calls.clone());
            let failure = block_on(runner.explain(input, control)).unwrap_err();
            assert_eq!(failure.error, error);
            assert_eq!(failure.steps, []);
        }
    }
    assert_eq!(calls.0.load(Ordering::Relaxed), 0);
}

#[test]
fn an_empty_container_still_counts_before_byte_measurement() {
    let mut limits = Limits::default();
    limits.run.max_message_bytes = 0;
    let runner = single(limits, Outcome::Complete);
    for leaf in [json!([]), json!({})] {
        let nested = (0..MAX).fold(leaf, |v, _| Value::Array(vec![Value::Null, v]));
        let error = block_on(runner.run(Message::new(nested))).unwrap_err();
        depth_error(&error, "message depth", "start", Some(1));
    }
}

#[test]
fn batches_recover_and_release_unread_messages() {
    let runner = single(Limits::default(), Outcome::Complete);
    let inputs = || [metadata(DEEP), Message::new(1), Message::new(arrays(DEEP))];
    let mut checks = runner.check_batch(inputs());
    let error = block_on(checks.next()).unwrap().unwrap_err();
    depth_error(&error, "metadata depth", "start", Some(1));
    assert_eq!(block_on(checks.next()), Some(Ok(())));
    drop(checks);

    let mut batch = runner.batch(inputs(), Options::new()).unwrap();
    assert_eq!(block_on(batch.next()), Some(Err(error)));
    let output = block_on(batch.next()).unwrap().unwrap();
    assert_eq!(output.completions()[0].message().payload(), &json!(1));
    drop(batch);
    drop(runner.run(metadata(DEEP)));
    drop(runner.batch(inputs(), options(2)).unwrap());
}

#[test]
fn earlier_errors_can_discard_unchecked_roots() {
    let mut limits = Limits::default();
    limits.run.max_pending = 0;
    limits.run.max_concurrency = 1;
    let runner = single(limits, Outcome::Complete);
    let input = || Message::with_metadata(arrays(DEEP), [("id".into(), objects(DEEP))].into());
    let error = block_on(runner.run(input())).unwrap_err();
    assert!(error.message().contains("pending branches"));
    let error = block_on(runner.run_with(input(), options(2))).unwrap_err();
    assert!(error.message().contains("concurrency"));
    let Err(error) = runner.batch([input()], options(2)) else {
        panic!("invalid width")
    };
    assert!(error.message().contains("concurrency"));
}

#[test]
fn tighter_limits_report_the_same_first_excess_write() {
    let fresh = || {
        Message::with_metadata(
            json!(["界", 2, true, null]),
            [("key".into(), json!("a\nb\\c"))].into(),
        )
    };
    let measured = fresh();
    let bytes = serde_json::to_vec(&measured).unwrap().len();
    let warm = single(Limits::default(), Outcome::Complete);
    warm.check(&measured).unwrap();
    for maximum in 0..bytes {
        let mut limits = Limits::default();
        limits.run.max_message_bytes = maximum;
        let tight = single(limits, |_| panic!("rejected before execution"));
        let expected = tight.check(&fresh()).unwrap_err();
        assert_eq!(tight.check(&measured).unwrap_err(), expected);
        assert_eq!(block_on(tight.run(measured.clone())).unwrap_err(), expected);
    }
    warm.check(&measured).unwrap();
}

#[test]
fn rebuilding_a_checked_message_revalidates_both_parts() {
    let runner = single(Limits::default(), |message| {
        let (mut payload, mut fields) = message.into_parts();
        if payload == 0 {
            payload = arrays(DEEP);
        } else {
            fields.insert("new".into(), objects(DEEP));
        }
        Outcome::Complete(Message::with_metadata(payload, fields))
    });
    for (id, resource) in [(0, "message depth"), (1, "metadata depth")] {
        let input = Message::new(id);
        runner.check(&input).unwrap();
        let error = block_on(runner.run(input)).unwrap_err();
        depth_error(&error, resource, "start", Some(1));
    }
}
