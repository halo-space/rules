use flows::{Error, Limits, Message, Outcome, Registry, Runner, error::Code, run::Options};
use serde_json::Value;

mod entry;
mod output;
mod vars;
mod wire;

const MAX: usize = 127;
const DEEP: usize = 20_000;

fn arrays(depth: usize) -> Value {
    (0..depth).fold(Value::Null, |child, _| Value::Array(vec![child]))
}

fn objects(depth: usize) -> Value {
    (0..depth).fold(Value::Null, |child, _| {
        Value::Object([("x".into(), child)].into_iter().collect())
    })
}

fn metadata(depth: usize) -> Message {
    Message::with_metadata(
        1,
        [("a".into(), Value::Null), ("z".into(), objects(depth))].into(),
    )
}

fn options(width: usize) -> Options {
    Options::new().with_concurrency(width.try_into().unwrap())
}

fn single(limits: Limits, call: impl Fn(Message) -> Outcome + Send + Sync + 'static) -> Runner {
    let mut registry = Registry::new();
    registry
        .bind("work", ["next"], move |_, message| {
            let outcome = call(message);
            Box::pin(async move { Ok(outcome) })
        })
        .unwrap();
    Runner::build_with(
        r#"{"id":"depth","entry":"start","nodes":[{"id":"start","kind":"work"}]}"#,
        &registry,
        limits,
    )
    .unwrap()
}

fn depth_error(error: &Error, resource: &str, node: &str, step: Option<usize>) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((error.node(), error.step()), (Some(node), step));
    assert!(
        error
            .message()
            .contains(&format!("'{resource}' exceeded: maximum 127, actual 128"))
    );
}
