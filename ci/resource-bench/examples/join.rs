//! Measure the execution window of a mixed join with no final matches.
use std::hint::black_box;

use rules::{Engine, Fact};
use serde_json::json;

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;
#[cfg(feature = "alloc")]
#[path = "join/probe.rs"]
mod probe;

const ROWS: usize = 10_000;
const GROUPS: usize = 100;
const SAMPLES: usize = 9;

#[derive(Clone, Copy)]
enum Case {
    Scan(usize),
    Bucket,
}

impl Case {
    fn prefixes(self) -> usize {
        match self {
            Self::Scan(count) => count,
            Self::Bucket => 4,
        }
    }

    fn visits(self) -> usize {
        match self {
            Self::Scan(count) => count + count * ROWS,
            Self::Bucket => self.prefixes() + ROWS + self.prefixes() * (ROWS / GROUPS),
        }
    }

    fn rule(self, alphas: &str) -> serde_json::Value {
        let mut predicates = Vec::new();
        if matches!(self, Self::Bucket) {
            predicates.push("a.group == b.group");
        }
        predicates.push(alphas);
        predicates.push("a.id == b.a");
        json!({
            "schemaVersion":"1.0", "id":"join",
            "rules":[{"id":"check", "when":[
                {"type":"prefix","as":"a"},
                {"type":"row","as":"b","where":predicates.join(" && ")}
            ],"then":[]}]
        })
    }

    fn facts(self) -> Vec<Fact> {
        let prefixes =
            (0..self.prefixes()).map(|id| Fact::new("prefix", id.to_string(), json!({"group":0})));
        let rows = (0..ROWS).map(|id| {
            Fact::new(
                "row",
                id.to_string(),
                json!({"ok":true,"a":"other","group":id % GROUPS}),
            )
        });
        prefixes.chain(rows).collect()
    }
}

#[cfg(feature = "alloc")]
fn measure(run: impl FnOnce()) -> (u64, usize) {
    meter::reset();
    run();
    let alloc = meter::snapshot();
    (alloc.calls, alloc.peak_bytes)
}

#[cfg(not(feature = "alloc"))]
fn measure(run: impl FnOnce()) -> u128 {
    let start = std::time::Instant::now();
    run();
    start.elapsed().as_nanos()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().expect("one, four or bucket");
    let case = match name.as_str() {
        "one" => Case::Scan(1),
        "four" => Case::Scan(4),
        "bucket" => Case::Bucket,
        _ => panic!("expected one, four or bucket"),
    };
    let count: usize = args.next().expect("Alpha count").parse().expect("integer");
    assert!(count > 0 && args.next().is_none());
    let alphas = vec!["b.ok"; count].join(" && ");
    let engine = Engine::build(case.rule(&alphas)).expect("valid join");
    let run = |facts: Vec<Fact>| {
        let output = engine.execute(black_box(facts)).expect("valid facts");
        assert_eq!(output.stats.visits, case.visits());
        assert_eq!(output.stats.hits, 0);
        drop(black_box(output));
    };
    for _ in 0..2 {
        run(case.facts());
    }
    let mut samples = std::array::from_fn::<_, SAMPLES, _>(|_| {
        let facts = case.facts();
        measure(|| run(facts))
    });
    samples.sort_unstable();
    let median = samples[SAMPLES / 2];
    print!("{name}/{count}\t{}", case.visits());
    #[cfg(feature = "alloc")]
    println!(
        "\t{}\t{}\t{}",
        median.0,
        median.1,
        probe::retained(case, &alphas)
    );
    #[cfg(not(feature = "alloc"))]
    println!("\t{median}");
}
