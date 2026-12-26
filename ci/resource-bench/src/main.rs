mod meter;

use meter::{Alloc, reset, snapshot};
use std::future::poll_fn;
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::task::Poll;
use std::time::Instant;

use flows::flow::{BoxFuture, Node};
use flows::run::Options;
use flows::{Error as FlowError, Message, Outcome, Registry, Runner};
use futures_util::StreamExt;
use rules::{Engine, Fact};
use serde::Serialize;
use serde_json::json;

const SAMPLES: usize = 24;
const FACTS: usize = 256;
const MESSAGES: usize = 32;
const WIDTH: NonZeroUsize = NonZeroUsize::new(8).expect("constant concurrency must be non-zero");

#[derive(Serialize)]
struct Latency {
    p50: u128,
    p95: u128,
    p99: u128,
}

#[derive(Serialize)]
struct Workload {
    unit: &'static str,
    items: usize,
    width: usize,
}

#[derive(Serialize)]
struct Run {
    name: &'static str,
    samples: usize,
    workload: Workload,
    latency_ns: Latency,
    alloc: Alloc,
}

impl Run {
    fn from(
        name: &'static str,
        unit: &'static str,
        items: usize,
        width: usize,
        mut samples: [u128; SAMPLES],
        alloc: Alloc,
    ) -> Self {
        samples.sort_unstable();
        Self {
            name,
            samples: samples.len(),
            workload: Workload { unit, items, width },
            latency_ns: Latency {
                p50: percentile(&samples, 50),
                p95: percentile(&samples, 95),
                p99: percentile(&samples, 99),
            },
            alloc,
        }
    }
}

fn percentile(samples: &[u128], percentile: usize) -> u128 {
    let index = samples.len().saturating_sub(1) * percentile / 100;
    samples[index]
}

#[derive(Serialize)]
struct Report {
    schema: &'static str,
    tool: &'static str,
    measure: Measure,
    runs: [Run; 2],
}

#[derive(Serialize)]
struct Measure {
    profile: &'static str,
    clock: &'static str,
    warmups: usize,
    samples: usize,
}

const RULES: &str = r#"{
    "schemaVersion":"1.0",
    "id":"resource",
    "rules":[{
        "id":"mark",
        "when":[{"type":"order","as":"o","where":"o.amount >= 10"}],
        "then":[{"type":"assign","target":"o.seen","value":"true"}]
    }]
}"#;

fn rule_facts() -> Vec<Fact> {
    (0..FACTS)
        .map(|id| Fact::new("order", id.to_string(), json!({"amount": id % 20})))
        .collect()
}

fn rule_metrics() -> Result<Run, rules::Error> {
    let engine = Engine::build(RULES)?;
    for _ in 0..2 {
        black_box(engine.execute(rule_facts())?);
    }
    reset();
    let mut samples = [0_u128; SAMPLES];
    for sample in &mut samples {
        let started = Instant::now();
        black_box(engine.execute(rule_facts())?);
        *sample = started.elapsed().as_nanos();
    }
    Ok(Run::from("rule", "facts", FACTS, 1, samples, snapshot()))
}

fn work<'a>(_: &'a Node<'a>, message: Message) -> BoxFuture<'a> {
    Box::pin(async move {
        let mut remaining = message.payload().as_u64().unwrap_or_default() % 8;
        poll_fn(move |cx| {
            if remaining == 0 {
                return Poll::Ready(());
            }
            remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        })
        .await;
        Ok(Outcome::Complete(message))
    })
}

fn flow_runner() -> Result<Runner, FlowError> {
    let mut registry = Registry::new();
    registry.bind("work", [], work)?;
    let graph = json!({
        "id":"resource",
        "entry":"work",
        "nodes":[{"id":"work","kind":"work"}]
    });
    Runner::build(graph, &registry)
}

fn flow_messages() -> impl Iterator<Item = Message> {
    (0..MESSAGES).map(Message::new)
}

fn flow_metrics() -> Result<Run, FlowError> {
    let runner = flow_runner()?;
    let options = Options::new().with_concurrency(WIDTH);
    for _ in 0..2 {
        black_box(pollster::block_on(
            runner
                .batch(flow_messages(), options.clone())?
                .collect::<Vec<_>>(),
        ));
    }
    reset();
    let mut samples = [0_u128; SAMPLES];
    for sample in &mut samples {
        let started = Instant::now();
        let outputs = pollster::block_on(
            runner
                .batch(flow_messages(), options.clone())?
                .collect::<Vec<_>>(),
        );
        if outputs.iter().any(Result::is_err) {
            return Err(FlowError::new(
                flows::error::Code::ComponentExecution,
                "resource benchmark batch failed",
            ));
        }
        black_box(outputs);
        *sample = started.elapsed().as_nanos();
    }
    Ok(Run::from(
        "flow",
        "messages",
        MESSAGES,
        WIDTH.get(),
        samples,
        snapshot(),
    ))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let report = Report {
        schema: "halo-space.resource.v1",
        tool: "halo-space-resource-bench-v1",
        measure: Measure {
            profile: "release",
            clock: "monotonic_ns",
            warmups: 2,
            samples: SAMPLES,
        },
        runs: [rule_metrics()?, flow_metrics()?],
    };
    println!("{}", serde_json::to_string(&report)?);
    Ok(())
}
