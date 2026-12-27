use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{
    Compiler, Engine, Error, Fact, Limits,
    error::{Code, Phase},
};
use serde_json::{Value, json};

mod counts;
mod identity;
mod order;
mod values;

fn item(id: &str) -> Fact {
    Fact::new("order", id, json!({}))
}

fn limits(count: usize) -> Limits {
    let mut limits = Limits::default();
    limits.run.max_updates = count;
    limits.run.max_events = count;
    limits.run.max_commands = count;
    limits
}

fn actions(expr: &str) -> [(&'static str, Value); 3] {
    let field = format!("{{{{{expr}}}}}");
    [
        (
            "updates",
            json!({"type":"assign","target":"o.total","value":expr}),
        ),
        (
            "events",
            json!({"type":"event","event":"priced","payload":{"items":[field]}}),
        ),
        (
            "commands",
            json!({"type":"invoke","name":"save","args":{"text":format!("total={field}")}}),
        ),
    ]
}

fn build(limits: &Limits, actions: &[Value]) -> (Engine, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut compiler = Compiler::with_limits(*limits);
    compiler
        .register("touch", 0, move |_| {
            count.fetch_add(1, Ordering::Relaxed);
            Ok(json!(7))
        })
        .expect("valid function");
    let engine = compiler
        .compile(json!({"schemaVersion":"1.0","id":"shop","rules":[{
            "id":"price","vars":[{"name":"amount","expression":"touch()"}],
            "when":[{"type":"order","as":"o"}],"then":actions
        }]}))
        .expect("valid actions");
    (engine, calls)
}

fn denied(error: &Error, name: &str, attempt: usize) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("price"));
    let location = error.location().expect("limit details");
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), name);
    assert_eq!(error.path(), Some("rules[0].then[0]"));
    assert!(error.message().contains(&format!("attempted {attempt}")));
}
