use std::cell::Cell;
use std::collections::BTreeMap;

use flows::{
    Error, Limits, Message, Outcome, Registry, Runner, Vars,
    run::{Input, Options, View},
};
use futures_util::{StreamExt, TryStreamExt};
use pollster::block_on;
use serde_json::json;

fn runner() -> Runner {
    let mut limits = Limits::default();
    limits.run.max_vars_bytes = 0;
    limits.run.max_message_bytes = 64;
    let mut registry = Registry::new();
    registry
        .bind("echo", [], |_, message| {
            Box::pin(async move { Ok(Outcome::Complete(message)) })
        })
        .unwrap();
    Runner::build_with(
        json!({"id":"batch","entry":"in","nodes":[{"id":"in","kind":"echo"}]}),
        &registry,
        limits,
    )
    .unwrap()
}

fn private() -> Vars {
    Vars::from(BTreeMap::from([("tenant".to_owned(), json!("A"))]))
}

#[test]
fn borrowed_collections_support_early_stop_and_reuse() {
    let runner = runner();
    let inputs = vec![
        Input::from(Message::new(0)),
        Input::from((private(), Message::new(1))),
        Input::from(Message::new(2)),
    ];
    let error = runner.check(&inputs[1]).unwrap_err();
    let pulled = Cell::new(0);
    let source = || inputs.iter().inspect(|_| pulled.set(pulled.get() + 1));
    drop(runner.check_batch(source()));
    assert_eq!(pulled.get(), 0);
    let checks = runner.check_batch(source());
    assert_eq!(pulled.get(), 0);
    assert_eq!(block_on(checks.try_collect::<()>()), Err(error.clone()));
    assert_eq!(pulled.get(), 2);

    let checked = block_on(runner.check_batch(&inputs).collect::<Vec<_>>());
    assert_eq!(checked, [Ok(()), Err(error), Ok(())]);
    assert_eq!(inputs[1].vars.get("tenant"), Some(&json!("A")));
    let output = block_on(
        runner
            .batch(inputs, Options::new())
            .unwrap()
            .map(|result| result.map(drop))
            .collect::<Vec<_>>(),
    );
    assert_eq!(output, checked);
}

#[test]
fn borrowed_pairs_and_views_use_independent_budgets() {
    let runner = runner();
    let pairs = [
        (private(), Message::new("x".repeat(128))),
        (Vars::new(), Message::new(1)),
        (private(), Message::new(2)),
        (Vars::new(), Message::new(3)),
    ];
    let expected = pairs.each_ref().map(|pair| runner.check(pair));
    assert!(
        expected[0]
            .as_ref()
            .unwrap_err()
            .message()
            .contains("message bytes")
    );
    assert!(
        expected[2]
            .as_ref()
            .unwrap_err()
            .message()
            .contains("variable bytes")
    );
    assert_eq!(expected[1], Ok(()));
    assert_eq!(expected[3], Ok(()));

    let parts = pairs.iter().map(|(vars, message)| (vars, message));
    assert_eq!(
        block_on(runner.check_batch(parts).collect::<Vec<_>>()),
        expected
    );
    assert_eq!(
        block_on(runner.check_batch(&pairs[..]).collect::<Vec<_>>()),
        expected
    );
    let views = [
        View::from(&pairs[0]),
        View::from(&pairs[1].1),
        View::from((&pairs[2].0, &pairs[2].1)),
        View::from(&pairs[3]),
    ];
    assert_eq!(
        block_on(runner.check_batch(views).collect::<Vec<_>>()),
        expected
    );
    let empty: &[Message] = &[];
    assert_eq!(block_on(runner.check_batch(empty).count()), 0);
}

#[test]
fn host_conversions_only_run_for_requested_items() {
    struct Owned<'a>(&'a Cell<usize>);
    impl From<Owned<'_>> for Input {
        fn from(item: Owned<'_>) -> Self {
            item.0.set(item.0.get() + 1);
            Message::new(0).into()
        }
    }
    fn first(
        runner: &Runner,
        items: impl IntoIterator<Item = impl Into<Input>>,
    ) -> Result<(), Error> {
        block_on(runner.check_batch(items).next()).unwrap()
    }
    let runner = runner();
    let converted = Cell::new(0);
    let items = || std::iter::repeat_with(|| Owned(&converted));
    drop(runner.check_batch(items()));
    assert_eq!(converted.get(), 0);
    first(&runner, items()).unwrap();
    assert_eq!(converted.get(), 1);
}
