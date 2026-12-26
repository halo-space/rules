//! Measure Flow forwarding and rebuilding separately from plan and input construction.
use std::hint::black_box;

use flows::{Emit, Error, Limits, Message, Outcome, Registry, Route, Runner, run::Options};
use serde_json::{Value, json};

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

const SAMPLES: usize = 21;

fn graph(arms: usize, kind: &str) -> Value {
    let mut nodes = vec![
        json!({"id":"split","kind":"pass"}),
        json!({"id":"end","kind":"end"}),
    ];
    let mut edges = Vec::new();
    for i in 0..arms {
        let id = format!("arm{i}");
        nodes.push(json!({"id":id,"kind":kind}));
        edges.push(json!({"from":"split","to":id,"route":"next"}));
        edges.push(json!({"from":id,"to":"end","route":"next"}));
    }
    json!({"id":"measure","entry":"split","nodes":nodes,"edges":edges})
}

fn send(message: Message) -> Result<Outcome, Error> {
    Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)]))
}

fn registry() -> Result<Registry, Error> {
    let mut registry = Registry::new();
    registry.bind("pass", ["next"], |_, message| {
        Box::pin(async move { send(message) })
    })?;
    registry.bind("rebuild", ["next"], |_, message| {
        Box::pin(async move {
            let (payload, metadata) = message.into_parts();
            send(Message::with_metadata(payload, metadata))
        })
    })?;
    registry.bind("end", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    Ok(registry)
}

fn input(items: usize) -> Message {
    let list = |count| Value::Array(vec![json!(0); count]);
    Message::with_metadata(
        list(items * 3 / 4),
        [("tags".into(), list(items / 4))].into(),
    )
}

#[cfg(not(feature = "alloc"))]
fn sample(run: impl FnOnce()) -> u128 {
    let start = std::time::Instant::now();
    run();
    start.elapsed().as_nanos()
}

#[cfg(feature = "alloc")]
fn sample(run: impl FnOnce()) -> (u64, usize) {
    meter::reset();
    run();
    let alloc = meter::snapshot();
    (alloc.calls, alloc.peak_bytes)
}

fn case(registry: &Registry, input: &Message, kind: &str, arms: usize, width: usize) {
    let bytes = serde_json::to_vec(input).unwrap().len();
    let mut limits = Limits::default();
    limits.run.max_message_bytes = bytes;
    limits.run.max_buffer_bytes = arms * bytes;
    let runner = Runner::build_with(graph(arms, kind), registry, limits).unwrap();
    let options = Options::new().with_concurrency(width.try_into().unwrap());
    let run = |message| {
        let output =
            pollster::block_on(runner.run_with(black_box(message), options.clone())).unwrap();
        assert_eq!(output.stats().steps, 1 + 2 * arms);
        assert_eq!(output.stats().emits, 1 + arms);
        assert_eq!(output.completions().len(), arms);
        drop(black_box(output));
    };
    for _ in 0..3 {
        run(input.clone());
    }
    let mut samples = std::array::from_fn::<_, SAMPLES, _>(|_| {
        let message = input.clone();
        sample(|| run(message))
    });
    samples.sort_unstable();
    let median = samples[SAMPLES / 2];
    print!("{kind}/{bytes}/{arms}/{width}");
    #[cfg(not(feature = "alloc"))]
    println!("\t{median}");
    #[cfg(feature = "alloc")]
    println!("\t{}\t{}", median.0, median.1);
}

fn main() {
    let registry = registry().unwrap();
    #[cfg(not(feature = "alloc"))]
    println!("case\tns");
    #[cfg(feature = "alloc")]
    println!("case\tcalls\tpeak_bytes");
    for items in [128, 4096, 32768] {
        let message = input(items);
        for (arms, width) in [(1, 1), (4, 1), (4, 4), (8, 4), (8, 8)] {
            case(&registry, &message, "pass", arms, width);
        }
        case(&registry, &message, "rebuild", 4, 4);
    }
}
