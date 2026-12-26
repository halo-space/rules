//! Full executions for the same rank distributions as the policy selection test.
use std::hint::black_box;

use rules::{Engine, Fact, Policy, Stats, error::Code};
use serde_json::json;

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

const RULES: usize = 1024;
const FACTS: usize = 64;
const SAMPLES: usize = 9;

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

fn sample(ranks: usize, policy: Policy, facts: &[Fact]) {
    let rules = (0..RULES)
        .map(|i| {
            json!({
                "id":format!("r{i}"),"rank":i*641 % ranks,
                "when":[{"type":"item","as":"i"}],"then":[]
            })
        })
        .collect::<Vec<_>>();
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"cost","policy":policy,"rules":rules
    }))
    .expect("benchmark plan");
    let hits = RULES * FACTS;
    let conflict = format!("unique hit policy expected at most one hit, got {hits}");
    let run = |input: Vec<Fact>| {
        let result = engine.execute(black_box(input));
        let selected = match policy {
            Policy::Unique => {
                let error = result.expect_err("conflict");
                assert_eq!(error.code(), Code::PolicyConflict);
                assert_eq!(error.message(), conflict);
                return;
            }
            Policy::All => hits,
            Policy::First => 1,
            Policy::Priority => hits / ranks,
        };
        let decision = result.expect("decision");
        assert_eq!(
            decision.stats,
            Stats {
                rules: RULES,
                patterns: RULES,
                visits: hits,
                bindings: hits,
                hits,
                selected,
                ..Stats::default()
            }
        );
        drop(black_box(decision));
    };
    for _ in 0..2 {
        run(facts.to_vec());
    }
    let mut samples = std::array::from_fn::<_, SAMPLES, _>(|_| {
        let input = facts.to_vec();
        measure(|| run(input))
    });
    samples.sort_unstable();
    let median = samples[SAMPLES / 2];
    print!("run/{ranks}/{policy:?}");
    #[cfg(feature = "alloc")]
    println!("\t{}\t{}", median.0, median.1);
    #[cfg(not(feature = "alloc"))]
    println!("\t{median}");
}

fn main() {
    let facts = (0..FACTS)
        .map(|i| Fact::new("item", i.to_string(), json!({})))
        .collect::<Vec<_>>();
    for ranks in [RULES, 4, 1] {
        for policy in [Policy::All, Policy::First, Policy::Priority, Policy::Unique] {
            sample(ranks, policy, &facts);
        }
    }
}
