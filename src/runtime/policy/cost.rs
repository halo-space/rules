//! Time selection on fresh, complete matcher output. Use release for large runs.
use std::cmp::Reverse;
use std::hint::black_box;
use std::time::Instant;

use serde_json::json;

use super::{Hit, Policy, select};
use crate::runtime::{Context, r#match::r#match};
use crate::{Compiler, Fact, error::Code, limits::Run};

const RULES: usize = if cfg!(debug_assertions) { 16 } else { 1024 };
const FACTS: usize = if cfg!(debug_assertions) { 4 } else { 64 };
const SAMPLES: usize = if cfg!(debug_assertions) { 1 } else { 15 };

#[test]
fn selection() {
    println!("hits={} hit_bytes={}", RULES * FACTS, size_of::<Hit<'_>>());
    for ranks in [RULES, 4, 1] {
        let rules = (0..RULES)
            .map(|i| {
                json!({
                    "id":format!("r{i}"),"rank":i*641 % ranks,
                    "when":[{"type":"item","as":"i"}],"then":[]
                })
            })
            .collect::<Vec<_>>();
        for policy in [Policy::All, Policy::First, Policy::Priority, Policy::Unique] {
            let input = json!({"schemaVersion":"1.0","id":"cost","policy":policy,"rules":rules});
            let plan = Compiler::new().plan(input.into()).expect("benchmark plan");
            let limits = Run::default();
            let facts = (0..FACTS)
                .map(|i| Fact::new("item", i.to_string(), json!({})))
                .collect();
            let ctx = Context::new(facts, &limits, plan.payloads());
            let handles = ctx.memory.candidate_handles("item");
            let mut order: Vec<_> = (0..RULES).collect();
            order.sort_by_key(|&i| (Reverse(i * 641 % ranks), i));

            let run = || {
                let (hits, _) = r#match(plan.rules(), &ctx, &limits, None).expect("match");
                assert_eq!(hits.len(), RULES * FACTS);
                let start = Instant::now();
                let result = black_box(select(black_box(hits), black_box(&plan)));
                let elapsed = start.elapsed().as_nanos();

                let count = match policy {
                    Policy::Unique => {
                        let error = result.expect_err("all rules matched");
                        assert_eq!(error.code(), Code::PolicyConflict);
                        assert_eq!(
                            error.message(),
                            format!(
                                "unique hit policy expected at most one hit, got {}",
                                RULES * FACTS
                            )
                        );
                        return elapsed;
                    }
                    Policy::All => RULES * FACTS,
                    Policy::First => 1,
                    Policy::Priority => RULES * FACTS / ranks,
                };
                let selected = result.expect("valid selection");
                assert_eq!(selected.len(), count);
                for (n, hit) in selected.iter().enumerate() {
                    assert_eq!(hit.rule.sequence, order[n / FACTS]);
                    assert_eq!(hit.bindings.get("i"), Some(handles[n % FACTS]));
                }
                elapsed
            };
            for _ in 0..2 {
                run();
            }
            let mut samples = std::array::from_fn::<_, SAMPLES, _>(|_| run());
            samples.sort_unstable();
            println!("select/{ranks}/{policy:?}\t{}", samples[SAMPLES / 2]);
        }
    }
}
