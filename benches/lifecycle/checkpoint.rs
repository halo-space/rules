use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput};
use rules::benchmark::Lifecycle;
use rules::{Fact, Limits};
use serde_json::json;

use super::fixture::{
    CHECKPOINT_PATH_COUNTS, configure, facts_with_unrelated_paths, rules_with_unrelated_paths,
};

pub(super) fn run(c: &mut Criterion, limits: Limits) {
    let mut group = c.benchmark_group("lifecycle/checkpoint");
    configure(&mut group);

    for count in CHECKPOINT_PATH_COUNTS {
        let source = rules_with_unrelated_paths(count);
        let lifecycle = Lifecycle::from_json(&source, limits)
            .expect("checkpoint lifecycle with unrelated paths should compile");
        let facts = facts_with_unrelated_paths(count);
        group.throughput(Throughput::Elements(1));

        group.bench_with_input(BenchmarkId::new("update", count), &facts, |b, facts| {
            b.iter_batched(
                || {
                    lifecycle
                        .load(facts.clone())
                        .expect("incremental matcher should load")
                },
                |mut runtime| {
                    runtime
                        .update(updated_order())
                        .expect("update should succeed");
                    black_box(runtime)
                },
                BatchSize::SmallInput,
            );
        });

        group.bench_with_input(BenchmarkId::new("retract", count), &facts, |b, facts| {
            b.iter_batched(
                || {
                    lifecycle
                        .load(facts.clone())
                        .expect("incremental matcher should load")
                },
                |mut runtime| {
                    runtime
                        .retract("order", "order-0")
                        .expect("retract should succeed");
                    black_box(runtime)
                },
                BatchSize::SmallInput,
            );
        });
    }

    group.finish();
}

fn updated_order() -> Fact {
    Fact::new(
        "order",
        "order-0",
        json!({ "userId":"user-1", "active":true }),
    )
}
