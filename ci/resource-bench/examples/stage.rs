//! Time staging with the component replies prepared outside the window.
use std::hint::black_box;
use std::sync::{Arc, Mutex};

use flows::{Emit, Limits, Message, Outcome, Registry, Route, Runner, error::Code, run::Options};
use serde_json::{Value, json};

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

const WIDTH: usize = 8;
const SAMPLES: usize = 15;
type Replies = Arc<Mutex<Vec<Option<Outcome>>>>;

fn runner(replies: Replies, maximum: usize) -> Runner {
    let mut registry = Registry::new();
    registry
        .bind("split", ["next"], |_, message| {
            Box::pin(
                async move { Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)])) },
            )
        })
        .unwrap();
    registry
        .bind("work", ["done"], move |ctx, _| {
            let reply = replies.lock().unwrap()[ctx.step() - 2].take().unwrap();
            Box::pin(async move { Ok(reply) })
        })
        .unwrap();
    let mut nodes = vec![json!({"id":"start","kind":"split"})];
    let mut edges = Vec::new();
    for i in 0..WIDTH {
        let id = format!("n{i}");
        nodes.push(json!({"id":id,"kind":"work"}));
        edges.push(json!({"from":"start","to":id,"route":"next"}));
    }
    let graph = json!({"id":"stage","entry":"start","nodes":nodes,"edges":edges});
    let mut limits = Limits::default();
    limits.run.max_buffer_bytes = maximum;
    Runner::build_with(graph, &registry, limits).unwrap()
}

fn messages(name: &str) -> (Message, usize) {
    let list = |n| Value::Array(vec![json!(0); n]);
    match name {
        "complete" => (Message::new(list(8192)), 1),
        "small" => (Message::new(1), 512),
        "text" => (Message::new("x".repeat(4096)), 32),
        _ => (
            Message::with_metadata(list(192), [("tags".into(), list(64))].into()),
            32,
        ),
    }
}

fn outcomes(name: &str, message: &Message, count: usize) -> Vec<Option<Outcome>> {
    let emit = Emit::new(Route::new("done").unwrap(), message.clone());
    (0..WIDTH)
        .map(|index| {
            let reply = match name {
                "complete" => Outcome::Complete(message.clone()),
                "batch" | "invalid" if index > 0 => Outcome::Complete(Message::new(0)),
                "batch" | "invalid" => {
                    let mut emits = vec![emit.clone(); count * WIDTH];
                    if name == "invalid" {
                        let deep = (0..128).fold(Value::Null, |v, _| Value::Array(vec![v]));
                        emits.push(Emit::new(emit.route().clone(), Message::new(deep)));
                    }
                    Outcome::Emit(emits)
                }
                _ => Outcome::Emit(vec![emit.clone(); count]),
            };
            Some(reply)
        })
        .collect()
}

#[cfg(not(feature = "alloc"))]
fn measure(run: impl FnOnce()) -> u128 {
    let start = std::time::Instant::now();
    run();
    start.elapsed().as_nanos()
}

#[cfg(feature = "alloc")]
fn measure(run: impl FnOnce()) -> (u64, usize) {
    meter::reset();
    run();
    let alloc = meter::snapshot();
    (alloc.calls, alloc.peak_bytes)
}

fn sample(name: &str) {
    let (message, count) = messages(name);
    let bytes = serde_json::to_vec(&message).unwrap().len();
    let total = WIDTH * count * bytes;
    let maximum = match name {
        "fit" => total,
        "late" => total - 1,
        "complete" => bytes,
        _ => (count * bytes).max(256) / 2,
    };
    let replies = Replies::default();
    let runner = runner(replies.clone(), maximum);
    if name == "warm" {
        runner.check(&message).unwrap();
    }
    let actual = if name == "batch" {
        total + (WIDTH - 1) * serde_json::to_vec(&Message::new(0)).unwrap().len()
    } else {
        total
    };
    let diagnostic = if name == "invalid" {
        "node 'n0': resource limit 'message depth' exceeded: maximum 127, actual 128".to_owned()
    } else {
        format!(
            "node 'n0': resource limit 'staged bytes' exceeded: maximum {maximum}, actual {actual}"
        )
    };
    let run = || {
        *replies.lock().unwrap() = outcomes(name, &message, count);
        let input = Message::new(0);
        let options = Options::new().with_concurrency(WIDTH.try_into().unwrap());
        let sample = measure(|| {
            let result = pollster::block_on(runner.run_with(black_box(input), options));
            if name == "fit" {
                let output = result.unwrap();
                assert_eq!(output.stats().steps, WIDTH + 1);
                assert_eq!(output.completions().len(), WIDTH * count);
                drop(black_box(output));
            } else {
                let error = result.unwrap_err();
                assert_eq!(error.code(), Code::ResourceLimitExceeded);
                assert_eq!((error.node(), error.step()), (Some("n0"), Some(2)));
                assert_eq!(error.message(), diagnostic);
            }
        });
        assert!(replies.lock().unwrap().iter().all(Option::is_none));
        sample
    };
    for _ in 0..2 {
        run();
    }
    let mut samples = std::array::from_fn::<_, SAMPLES, _>(|_| run());
    samples.sort_unstable();
    let median = samples[SAMPLES / 2];
    #[cfg(not(feature = "alloc"))]
    println!("{name}\t{median}");
    #[cfg(feature = "alloc")]
    println!("{name}\t{}\t{}", median.0, median.1);
}

fn main() {
    for name in [
        "complete", "peers", "batch", "text", "small", "warm", "invalid", "late", "fit",
    ] {
        sample(name);
    }
}
