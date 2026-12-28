//! One bound handler, one connected route and a chain of nodes.
use std::hint::black_box;

use flows::{Completion, Emit, Message, Outcome, Registry, Route, Runner, inspect};
use serde_json::json;

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

fn chain(nodes: usize) -> String {
    let steps: Vec<_> = (0..nodes)
        .map(|i| json!({"id":format!("n{i}"),"kind":"x"}))
        .collect();
    let edges: Vec<_> = (1..nodes)
        .map(|i| json!({"from":format!("n{}", i-1),"route":"route0","to":format!("n{i}")}))
        .collect();
    json!({"id":"g","entry":"n0","nodes":steps,"edges":edges}).to_string()
}

fn registry(labels: &[String]) -> Registry {
    let mut registry = Registry::new();
    registry
        .bind("x", labels.iter().map(String::as_str), |_, message| {
            Box::pin(async move {
                Ok(Outcome::Emit(vec![Emit::new(
                    Route::new("route0")?,
                    message,
                )]))
            })
        })
        .unwrap();
    registry
}

#[cfg(feature = "alloc")]
fn measure<T>(sample: impl FnOnce() -> T) -> T {
    meter::reset();
    let base = meter::live();
    let result = black_box(sample());
    let live = meter::live() - base;
    let alloc = meter::snapshot();
    println!("{}\t{}\t{live}", alloc.calls, alloc.peak_bytes);
    result
}

#[cfg(not(feature = "alloc"))]
fn measure<T>(sample: impl FnOnce() -> T) -> T {
    let start = std::time::Instant::now();
    let result = black_box(sample());
    let elapsed = start.elapsed();
    println!("{}", elapsed.as_nanos());
    result
}

fn main() {
    let mut args = std::env::args().skip(1);
    let stage = args.next().expect("build, preview or run");
    let nodes: usize = args.next().unwrap().parse().unwrap();
    let width: usize = args.next().unwrap().parse().unwrap();
    assert!(nodes > 0 && width > 0);
    let text = chain(nodes);
    let labels: Vec<_> = (0..width).map(|i| format!("route{i}")).collect();
    let last = format!("n{}", nodes - 1);
    print!("{stage}\t{nodes}\t{width}\t{}\t", text.len());
    match stage.as_str() {
        "build" => {
            let registry = registry(&labels);
            let runner = measure(|| Runner::build(&text, &registry).unwrap());
            assert_eq!(runner.id(), "g");
        }
        "preview" => {
            let registry = registry(&labels);
            let graph = measure(|| inspect::graph(&text, &registry).unwrap());
            assert_eq!(graph.nodes.len(), nodes);
            for node in &graph.nodes {
                let inspect::Check::Checked { routes, exits } = &node.check else {
                    panic!("unverified node")
                };
                assert_eq!(routes.len(), width);
                assert_eq!(exits.len(), width - usize::from(node.id != last));
                assert_eq!(
                    exits.first().map(|route| route.as_str()),
                    labels.get(usize::from(node.id != last)).map(String::as_str)
                );
            }
        }
        "run" => {
            let runner = Runner::build(&text, &registry(&labels)).unwrap();
            let run = || pollster::block_on(runner.run(Message::new(1))).unwrap();
            drop(run());
            let out = measure(run);
            assert_eq!(out.stats().steps, nodes);
            assert_eq!(out.stats().emits, nodes);
            assert!(
                matches!(out.completions(), [Completion::Unhandled {node, route, ..}] if node == &last && route.as_str() == "route0")
            );
        }
        _ => panic!("unknown stage"),
    }
}
