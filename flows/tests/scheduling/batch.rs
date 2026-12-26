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
    Runner::build(graph.to_string(), &registry)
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
    assert_eq!(
        block_on(
            runner
                .batch(std::iter::empty::<Message>(), options(2))?
                .count()
        ),
        0
    );
    Ok(())
}

#[test]
fn batch_admission_is_lazy_and_has_no_component_calls() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let runner = build(probe.clone())?;
    let pulled = Cell::new(0);
    let input = (3..).map(|id| {
        pulled.set(pulled.get() + 1);
        Message::new(id)
    });
    let mut checks = runner.check_batch(input);
    assert_eq!(pulled.get(), 0);
    assert!(block_on(checks.next()).expect("first admission").is_ok());
    assert_eq!(pulled.get(), 1);
    assert!(block_on(checks.next()).expect("second admission").is_ok());
    assert_eq!(pulled.get(), 2);
    assert_eq!(probe.done(), Vec::<usize>::new());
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
    let invalid = runner.batch(std::iter::empty::<Message>(), options(17));
    assert!(matches!(invalid, Err(error) if error.code() == Code::ResourceLimitExceeded));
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
    use flows::Vars;
    use std::collections::BTreeMap;

    let mut registry = Registry::new();
    registry.bind("read", [], |ctx, message| {
        Box::pin(async move {
            let tenant = ctx.vars().get("tenant");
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
                ctx.vars().get("tenant"),
                message.payload(),
                ctx.step()
            ]))))
        })
    })?;
    let graph = json!({"id":"batch","entry":"read","nodes":[{"id":"read","kind":"read"}]});
    let runner = Runner::build(graph, &registry)?;
    let mut inputs: Vec<_> = ["a", "b", "a", "b"]
        .into_iter()
        .enumerate()
        .map(|(id, tenant)| {
            (
                Vars::from(BTreeMap::from([("tenant".into(), json!(tenant))])),
                Message::new(id),
            )
        })
        .collect();
    inputs.push((Vars::new(), Message::new(4)));
    let expected: Vec<_> = inputs
        .iter()
        .cloned()
        .map(|item| block_on(runner.run(item)))
        .collect();
    let actual = block_on(runner.batch(inputs, options(2))?.collect::<Vec<_>>());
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

#[test]
fn mixed_inputs_share_one_admission_and_execution_contract()
-> Result<(), Box<dyn std::error::Error>> {
    use flows::{Vars, run::Input};
    use std::collections::BTreeMap;

    let mut registry = Registry::new();
    registry.bind("read", [], |ctx, message| {
        Box::pin(async move {
            let (payload, metadata) = message.into_parts();
            Ok(Outcome::Complete(Message::with_metadata(
                json!([ctx.vars().get("tenant"), payload]),
                metadata,
            )))
        })
    })?;
    let graph = json!({"id":"mixed","entry":"n","nodes":[{"id":"n","kind":"read"}]});
    let runner = Runner::build(graph, &registry)?;
    let vars = Vars::from(BTreeMap::from([("tenant".into(), json!("north"))]));
    let pair = (vars, Message::new(1));
    let single = block_on(runner.run(pair.clone()))?;
    assert_eq!(block_on(runner.run_with(pair.clone(), options(2)))?, single);
    let report = block_on(runner.explain(pair.clone(), options(2)))?;
    assert_eq!(report.output, single);
    assert_eq!(report.steps.len(), 1);
    assert_eq!(
        single.completions()[0].message().payload(),
        &json!(["north", 1])
    );
    assert_eq!(single.completions()[0].message().metadata().len(), 0);

    let inputs = [Input::from(pair), Input::from(Message::new(2))];
    let checked = block_on(runner.check_batch(inputs.clone()).collect::<Vec<_>>());
    assert_eq!(checked, [Ok(()), Ok(())]);
    let results = block_on(runner.batch(inputs, options(2))?.collect::<Vec<_>>());
    let plain = block_on(runner.run(Message::new(2)))?;
    assert_eq!(
        plain.completions()[0].message().payload(),
        &json!([null, 2])
    );
    assert_eq!(results, [Ok(single), Ok(plain)]);
    Ok(())
}
