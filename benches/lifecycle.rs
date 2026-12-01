#[path = "lifecycle/checkpoint.rs"]
mod checkpoint;
#[path = "lifecycle/fixture.rs"]
mod fixture;

use std::hint::black_box;

use criterion::{
    BatchSize, BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
    measurement::WallTime,
};
use rules::benchmark::Lifecycle;
use rules::{Engine, Fact, Limits};
use serde_json::json;

use fixture::{
    JOIN, SIZES, UNRELATED_PATH_COUNTS, configure, facts, facts_with_noise,
    facts_with_unrelated_paths, rules_with_unrelated_paths,
};

fn run(c: &mut Criterion) {
    let limits = Limits::default();
    let engine =
        Engine::from_json_with_limits(JOIN, limits).expect("benchmark rule should compile");
    let lifecycle = Lifecycle::from_json(JOIN, limits).expect("benchmark lifecycle should compile");
    cold(c, &engine, &lifecycle);
    mutation(c, &engine, &lifecycle);
    unrelated_facts(c, &lifecycle);
    unrelated_paths(c, limits);
    checkpoint::run(c, limits);
}

fn unrelated_facts(c: &mut Criterion, lifecycle: &Lifecycle) {
    let mut unrelated = c.benchmark_group("lifecycle/unrelated");
    configure(&mut unrelated);
    for size in SIZES {
        let facts = facts_with_noise(size);
        unrelated.throughput(Throughput::Elements(1));
        unrelated.bench_with_input(
            BenchmarkId::new("incremental_update", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || {
                        lifecycle
                            .load(facts.clone())
                            .expect("incremental matcher should load")
                    },
                    |mut runtime| {
                        runtime
                            .update(Fact::new(
                                "order",
                                "order-0",
                                json!({ "userId":"user-1", "active":true }),
                            ))
                            .expect("update should succeed");
                        black_box(
                            runtime
                                .matched()
                                .expect("incremental matcher should settle"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }
    unrelated.finish();
}

fn unrelated_paths(c: &mut Criterion, limits: Limits) {
    let mut unrelated = c.benchmark_group("lifecycle/unrelated_paths");
    configure(&mut unrelated);
    for count in UNRELATED_PATH_COUNTS {
        let source = rules_with_unrelated_paths(count);
        let lifecycle = Lifecycle::from_json(&source, limits)
            .expect("benchmark lifecycle with unrelated paths should compile");
        let facts = facts_with_unrelated_paths(count);
        unrelated.throughput(Throughput::Elements(1));
        unrelated.bench_with_input(
            BenchmarkId::new("incremental_update", count),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || {
                        lifecycle
                            .load(facts.clone())
                            .expect("incremental matcher should load")
                    },
                    |mut runtime| {
                        runtime
                            .update(Fact::new(
                                "order",
                                "order-0",
                                json!({ "userId":"user-1", "active":true }),
                            ))
                            .expect("update should succeed");
                        black_box(
                            runtime
                                .matched()
                                .expect("incremental matcher should settle"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }
    unrelated.finish();
}

fn cold(c: &mut Criterion, engine: &Engine, lifecycle: &Lifecycle) {
    let mut cold = c.benchmark_group("lifecycle/cold");
    configure(&mut cold);

    for size in SIZES {
        let facts = facts(size);
        cold.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));
        cold.bench_with_input(BenchmarkId::new("scan", size), &facts, |b, facts| {
            b.iter_batched(
                || facts.clone(),
                |facts| black_box(engine.execute(facts).expect("scan should execute")),
                BatchSize::SmallInput,
            );
        });
        cold.bench_with_input(BenchmarkId::new("incremental", size), &facts, |b, facts| {
            b.iter_batched(
                || facts.clone(),
                |facts| {
                    let runtime = lifecycle
                        .load(facts)
                        .expect("incremental matcher should load");
                    black_box(
                        runtime
                            .matched()
                            .expect("incremental matcher should settle"),
                    )
                },
                BatchSize::SmallInput,
            );
        });
    }
    cold.finish();
}

fn mutation(c: &mut Criterion, engine: &Engine, lifecycle: &Lifecycle) {
    let mut mutation = c.benchmark_group("lifecycle/mutation");
    configure(&mut mutation);
    for size in SIZES {
        let facts = facts(size);
        mutation.throughput(Throughput::Elements(1));
        bench_incremental_insert(&mut mutation, size, &facts, lifecycle);
        bench_incremental_update(&mut mutation, size, &facts, lifecycle);
        bench_scan_insert(&mut mutation, size, &facts, engine);
        bench_scan_update(&mut mutation, size, &facts, engine);
        bench_incremental_retract(&mut mutation, size, &facts, lifecycle);
        bench_scan_retract(&mut mutation, size, &facts, engine);
    }
    mutation.finish();
}

fn bench_incremental_insert(
    group: &mut BenchmarkGroup<'_, WallTime>,
    size: usize,
    facts: &[Fact],
    lifecycle: &Lifecycle,
) {
    group.bench_with_input(
        BenchmarkId::new("incremental_insert", size),
        facts,
        |b, facts| {
            b.iter_batched(
                || {
                    lifecycle
                        .load(facts.to_vec())
                        .expect("incremental matcher should load")
                },
                |mut runtime| {
                    runtime
                        .insert(Fact::new(
                            "order",
                            format!("order-{size}"),
                            json!({ "userId": "user-1", "active": true }),
                        ))
                        .expect("insert should succeed");
                    black_box(
                        runtime
                            .matched()
                            .expect("incremental matcher should settle"),
                    )
                },
                BatchSize::SmallInput,
            );
        },
    );
}

fn bench_incremental_update(
    group: &mut BenchmarkGroup<'_, WallTime>,
    size: usize,
    facts: &[Fact],
    lifecycle: &Lifecycle,
) {
    group.bench_with_input(
        BenchmarkId::new("incremental_update", size),
        facts,
        |b, facts| {
            b.iter_batched(
                || {
                    lifecycle
                        .load(facts.to_vec())
                        .expect("incremental matcher should load")
                },
                |mut runtime| {
                    runtime
                        .update(Fact::new(
                            "order",
                            "order-0",
                            json!({ "userId": "user-1", "active": true }),
                        ))
                        .expect("update should succeed");
                    black_box(
                        runtime
                            .matched()
                            .expect("incremental matcher should settle"),
                    )
                },
                BatchSize::SmallInput,
            );
        },
    );
}

fn bench_scan_insert(
    group: &mut BenchmarkGroup<'_, WallTime>,
    size: usize,
    facts: &[Fact],
    engine: &Engine,
) {
    group.bench_with_input(BenchmarkId::new("scan_insert", size), facts, |b, facts| {
        b.iter_batched(
            || {
                let mut current = facts.to_vec();
                current.push(Fact::new(
                    "order",
                    format!("order-{size}"),
                    json!({ "userId": "user-1", "active": true }),
                ));
                current
            },
            |facts| black_box(engine.execute(facts).expect("scan should execute")),
            BatchSize::SmallInput,
        );
    });
}

fn bench_scan_update(
    group: &mut BenchmarkGroup<'_, WallTime>,
    size: usize,
    facts: &[Fact],
    engine: &Engine,
) {
    group.bench_with_input(BenchmarkId::new("scan_update", size), facts, |b, facts| {
        b.iter_batched(
            || {
                let mut current = facts.to_vec();
                let order = current
                    .iter_mut()
                    .find(|fact| fact.fact_type == "order" && fact.id == "order-0")
                    .expect("fixture order should exist");
                order.data = json!({ "userId": "user-1", "active": true });
                current
            },
            |facts| black_box(engine.execute(facts).expect("scan should execute")),
            BatchSize::SmallInput,
        );
    });
}

fn bench_incremental_retract(
    group: &mut BenchmarkGroup<'_, WallTime>,
    size: usize,
    facts: &[Fact],
    lifecycle: &Lifecycle,
) {
    group.bench_with_input(
        BenchmarkId::new("incremental_retract", size),
        facts,
        |b, facts| {
            b.iter_batched(
                || {
                    lifecycle
                        .load(facts.to_vec())
                        .expect("incremental matcher should load")
                },
                |mut runtime| {
                    runtime
                        .retract("order", "order-0")
                        .expect("retract should succeed");
                    black_box(
                        runtime
                            .matched()
                            .expect("incremental matcher should settle"),
                    )
                },
                BatchSize::SmallInput,
            );
        },
    );
}

fn bench_scan_retract(
    group: &mut BenchmarkGroup<'_, WallTime>,
    size: usize,
    facts: &[Fact],
    engine: &Engine,
) {
    group.bench_with_input(BenchmarkId::new("scan_retract", size), facts, |b, facts| {
        b.iter_batched(
            || {
                facts
                    .iter()
                    .filter(|fact| !(fact.fact_type == "order" && fact.id == "order-0"))
                    .cloned()
                    .collect::<Vec<_>>()
            },
            |facts| black_box(engine.execute(facts).expect("scan should execute")),
            BatchSize::SmallInput,
        );
    });
}

criterion_group!(benches, run);
criterion_main!(benches);
