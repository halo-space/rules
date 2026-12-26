use std::cell::Cell;
use std::pin::pin;
use std::sync::{Arc, Weak};
use std::task::{Context, Waker};

use event_listener::Event;
use flows::{
    Component, Message, Outcome, Output, Registry, Route, Runner,
    error::Code,
    flow::{BoxFuture, Node},
    run::Options,
};
use futures_util::{Stream, StreamExt};
use pollster::block_on;
use rules::{Cache, Compiler, Engine, Fact};
use serde_json::{Value, json};

use super::rounds;

const GRAPH: &str = r#"{"id":"check","entry":"a","nodes":[{"id":"a","kind":"check"}]}"#;

struct Check {
    gate: Arc<Event>,
    engine: Arc<Engine>,
}

impl Component for Check {
    fn routes(&self) -> &[Route] {
        &[]
    }

    fn execute<'a>(&'a self, _: &'a Node<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            let (data, _) = message.into_parts();
            if data["wait"] == true {
                self.gate.listen().await;
            }
            let decision = self
                .engine
                .execute(Fact::new("item", "1", data))
                .expect("valid item");
            assert_eq!(
                decision.matched.len(),
                1,
                "the version-specific predicate must match"
            );
            Ok(Outcome::Complete(Message::new(
                decision.version.expect("version"),
            )))
        })
    }
}

struct Version {
    runner: Runner,
    engine: Weak<Engine>,
}

fn build(
    id: usize,
    cache: &Cache,
    gate: &Arc<Event>,
) -> Result<Version, Box<dyn std::error::Error>> {
    let rules = json!({
        "schemaVersion":"1.0","id":"items","version":id.to_string(),
        "rules":[{"id":"current","when":[{
            "type":"item","as":"i","where":format!("i.n == {id}")
        }],"then":[]}]
    });
    let engine = Arc::new(Compiler::new().compile_cached(rules, cache)?);
    let witness = Arc::downgrade(&engine);
    let gate = gate.clone();
    let mut registry = Registry::new();
    registry.register("check", move |_: &Value| {
        Ok(Check {
            gate: gate.clone(),
            engine: engine.clone(),
        })
    })?;
    let runner = Runner::build(GRAPH, &registry)?;
    Ok(Version {
        runner,
        engine: witness,
    })
}

fn item(id: usize) -> Message {
    Message::new(json!({"n":id}))
}

fn verify(output: &Output, id: usize) {
    assert_eq!(output.stats().steps, 1);
    assert_eq!(output.completions()[0].message().payload(), &id.to_string());
}

#[test]
fn admitted_batches_drain_on_their_original_version() -> Result<(), Box<dyn std::error::Error>> {
    let cache = Cache::new(1)?;
    let gate = Arc::new(Event::new());
    let mut active = build(0, &cache, &gate)?;
    for next in 1..=rounds() {
        let old = next - 1;
        let retired = active.engine.clone();
        {
            // Width one keeps the second item unstarted across the host swap.
            let snapshot = active.runner.clone();
            let inputs = [Message::new(json!({"n":old,"wait":true})), item(old)];
            let pulled = Cell::new(0);
            let inputs = inputs.into_iter().inspect(|_| pulled.set(pulled.get() + 1));
            let mut batch = pin!(snapshot.batch(inputs, Options::new())?);
            let mut cx = Context::from_waker(Waker::noop());
            assert!(batch.as_mut().poll_next(&mut cx).is_pending());
            assert_eq!(pulled.get(), 1);

            let error = Runner::build(GRAPH, &Registry::new()).expect_err("missing component");
            assert_eq!(error.code(), Code::UnknownComponent);
            verify(&block_on(active.runner.run(item(old)))?, old);

            active = build(next, &cache, &gate)?;
            assert_eq!(cache.len(), 1);
            assert!(cache.bytes() > 0);
            // Leave alternate plans in the single-entry cache for the next eviction.
            if next.is_multiple_of(2) {
                cache.clear();
                assert!(cache.is_empty());
                assert_eq!(cache.bytes(), 0);
            }
            assert!(retired.upgrade().is_some());
            verify(&block_on(active.runner.run(item(next)))?, next);

            assert_eq!(gate.notify(1), 1);
            for _ in 0..2 {
                let output = block_on(batch.next()).expect("two admitted items")?;
                verify(&output, old);
            }
            assert!(block_on(batch.next()).is_none());
            assert_eq!(pulled.get(), 2);
        }
        assert!(retired.upgrade().is_none(), "retained version {old}");
    }
    cache.clear();
    assert_eq!(cache.bytes(), 0);
    drop(active.runner);
    assert!(active.engine.upgrade().is_none());
    Ok(())
}
