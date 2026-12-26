use std::alloc::{GlobalAlloc, Layout, System};
use std::future::poll_fn;
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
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

static ALLOCS: AtomicU64 = AtomicU64::new(0);
static DEALLOCS: AtomicU64 = AtomicU64::new(0);
static CURRENT: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Meter;

#[global_allocator]
static METER: Meter = Meter;

unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The layout comes from the allocator contract.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            record_alloc(layout.size());
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The layout comes from the allocator contract.
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            record_alloc(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: The pointer and layout come from the allocator contract.
        unsafe { System.dealloc(pointer, layout) };
        DEALLOCS.fetch_add(1, Ordering::Relaxed);
        CURRENT.fetch_sub(layout.size(), Ordering::Relaxed);
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: The pointer and layouts come from the allocator contract.
        let next = unsafe { System.realloc(pointer, layout, size) };
        if !next.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            if size >= layout.size() {
                record_alloc(size - layout.size());
            } else {
                CURRENT.fetch_sub(layout.size() - size, Ordering::Relaxed);
            }
        }
        next
    }
}

fn record_alloc(size: usize) {
    let current = CURRENT
        .fetch_add(size, Ordering::Relaxed)
        .saturating_add(size);
    let mut peak = PEAK.load(Ordering::Relaxed);
    while current > peak {
        match PEAK.compare_exchange_weak(peak, current, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break,
            Err(next) => peak = next,
        }
    }
}

fn reset_meter() {
    ALLOCS.store(0, Ordering::Relaxed);
    DEALLOCS.store(0, Ordering::Relaxed);
    let current = CURRENT.load(Ordering::Relaxed);
    BASE.store(current, Ordering::Relaxed);
    PEAK.store(current, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
struct Snapshot {
    allocs: u64,
    deallocs: u64,
    peak: usize,
}

fn snapshot() -> Snapshot {
    Snapshot {
        allocs: ALLOCS.load(Ordering::Relaxed),
        deallocs: DEALLOCS.load(Ordering::Relaxed),
        peak: PEAK
            .load(Ordering::Relaxed)
            .saturating_sub(BASE.load(Ordering::Relaxed)),
    }
}

#[derive(Serialize)]
struct Latency {
    p50: u128,
    p95: u128,
    p99: u128,
}

#[derive(Serialize)]
struct Alloc {
    calls: u64,
    frees: u64,
    peak_bytes: usize,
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
        snapshot: Snapshot,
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
            alloc: Alloc {
                calls: snapshot.allocs,
                frees: snapshot.deallocs,
                peak_bytes: snapshot.peak,
            },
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
    reset_meter();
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
    reset_meter();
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
