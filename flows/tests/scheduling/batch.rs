use std::cell::Cell;

use flows::{error::Code, run::Cancellation};
use futures_util::StreamExt;
use pollster::block_on;

use super::*;

fn build(probe: Arc<Probe>) -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("item", [], move |ctx, message| {
        let probe = probe.clone();
        Box::pin(async move {
            assert_eq!(ctx.step(), 1);
            let id = serde_json::from_value(message.payload().clone()).expect("numeric id");
            probe.visit(id).await;
            if id == 1 {
                return Err(Error::new(Code::ComponentExecution, "rejected item"));
            }
            Ok(Outcome::Complete(message))
        })
    })?;
    let graph = json!({"id":"batch","entry":"item","nodes":[{"id":"item","kind":"item"}]});
    Plan::from_json(graph.to_string(), &registry).map(Runner::new)
}

#[test]
fn ordered_results_include_independent_errors() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let runner = build(probe.clone())?;
    let batch = runner.batch((0..4).map(Message::new), options(2))?;
    let outputs = block_on(batch.collect::<Vec<_>>());
    assert_eq!(probe.peak(), 2);
    assert_eq!(probe.done()[..2], [1, 0]);
    assert_eq!(outputs.len(), 4);
    for (id, result) in outputs.into_iter().enumerate() {
        if id == 1 {
            let error = result.expect_err("second item failed");
            assert_eq!(error.code(), Code::ComponentExecution);
            assert_eq!(error.step(), Some(1));
        } else {
            assert_eq!(result?.completions()[0].message().payload(), &json!(id));
        }
    }
    Ok(())
}

#[test]
fn stops_pulling_at_the_window_and_drops_outstanding_work() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let runner = build(probe.clone())?;
    let pulled = Cell::new(0);
    let input = (3..).map(|i| {
        pulled.set(pulled.get() + 1);
        Message::new(i)
    });
    let batch = runner.batch(input, options(2))?;
    assert_eq!(pulled.get(), 0);
    let first = block_on(batch.take(1).collect::<Vec<_>>());
    assert!(first[0].is_ok());
    assert_eq!(pulled.get(), 2);
    assert_eq!(probe.done(), [3]);
    assert_eq!(block_on(runner.batch([], options(2))?.count()), 0);
    Ok(())
}

#[test]
fn width_applies_across_messages_without_multiplying_branch_concurrency() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let runner = fan(probe.registry()?, Limits::default())?;
    let batch = runner.batch((0..6).map(Message::new), options(2))?;
    let outputs = block_on(batch.collect::<Vec<_>>());
    assert_eq!(probe.peak(), 2);
    assert_eq!(probe.done().len(), 18);
    for (index, output) in outputs.into_iter().enumerate() {
        assert_eq!(
            output?.completions()[0].message().payload(),
            &json!(["a", 2, index])
        );
    }
    Ok(())
}

#[test]
fn validates_width_up_front_and_checks_shared_cancellation_per_input() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let runner = build(probe.clone())?;
    assert!(
        matches!(runner.batch([],options(17)), Err(error) if error.code() == Code::ResourceLimitExceeded)
    );
    let token = Cancellation::new();
    let batch = runner.batch(
        (0..3).map(Message::new),
        options(2).with_cancellation(token.clone()),
    )?;
    token.cancel();
    let outputs = block_on(batch.collect::<Vec<_>>());
    assert_eq!(outputs.len(), 3);
    for result in outputs {
        assert_eq!(result.expect_err("cancelled").code(), Code::Cancelled);
    }
    assert_eq!(probe.done(), Vec::<usize>::new());
    Ok(())
}

#[test]
fn interleaved_contexts_match_independent_runs() -> Result<(), Error> {
    use flows::Context;
    use std::collections::BTreeMap;

    let mut registry = Registry::new();
    registry.bind("read", [], |ctx, message| {
        Box::pin(async move {
            let tenant = ctx.get("tenant");
            if tenant == Some(&json!("a")) {
                pause().await;
            }
            if message.payload() == 1 {
                return Err(Error::new(
                    Code::ComponentExecution,
                    format!("denied {tenant:?}"),
                ));
            }
            Ok(Outcome::Complete(Message::new(json!([
                ctx.get("tenant"),
                message.payload(),
                ctx.step()
            ]))))
        })
    })?;
    let graph = json!({"id":"batch","entry":"read","nodes":[{"id":"read","kind":"read"}]});
    let runner = Runner::new(Plan::from_value(graph, &registry)?);
    let mut inputs: Vec<_> = ["a", "b", "a", "b"]
        .into_iter()
        .enumerate()
        .map(|(id, tenant)| {
            (
                Context::from_variables(BTreeMap::from([("tenant".into(), json!(tenant))])),
                Message::new(id),
            )
        })
        .collect();
    inputs.push((Context::new(), Message::new(4)));
    let expected: Vec<_> = inputs
        .iter()
        .cloned()
        .map(|(ctx, message)| block_on(runner.run_with(ctx, message)))
        .collect();
    let actual = block_on(runner.batch_with(inputs, options(2))?.collect::<Vec<_>>());
    assert_eq!(actual, expected);
    assert_eq!(
        actual[0].as_ref().unwrap().completions()[0]
            .message()
            .payload(),
        &json!(["a", 0, 1])
    );
    assert_eq!(actual[1].as_ref().unwrap_err().node(), Some("read"));
    assert_eq!(
        actual[3].as_ref().unwrap().completions()[0]
            .message()
            .payload(),
        &json!(["b", 3, 1])
    );
    assert_eq!(
        actual[4].as_ref().unwrap().completions()[0]
            .message()
            .payload(),
        &json!([null, 4, 1])
    );
    Ok(())
}
