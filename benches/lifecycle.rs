#[path = "lifecycle/checkpoint.rs"]
mod checkpoint;
#[path = "lifecycle/fixture.rs"]
mod fixture;

use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use rules::benchmark::Topology;
use rules::{Engine, Fact, Limits};
use serde_json::json;

use fixture::{
    JOIN, SIZES, UNRELATED_PATH_COUNTS, configure, facts, facts_with_noise,
    facts_with_unrelated_paths, rules_with_unrelated_paths,
};

fn lifecycle(c: &mut Criterion) {
    let limits = Limits::default();
    let engine =
        Engine::from_json_with_limits(JOIN, limits).expect("benchmark rule should compile");
    let topology = Topology::from_json(JOIN, limits).expect("benchmark topology should compile");
    cold(c, &engine, &topology);
    mutation(c, &engine, &topology);
    unrelated_facts(c, &topology);
    unrelated_paths(c, limits);
    checkpoint::run(c, limits);
}

fn unrelated_facts(c: &mut Criterion, topology: &Topology) {
    let mut unrelated = c.benchmark_group("lifecycle/unrelated");
    configure(&mut unrelated);
    for size in SIZES {
        let facts = facts_with_noise(size);
        unrelated.throughput(Throughput::Elements(1));
        unrelated.bench_with_input(
            BenchmarkId::new("network_update", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || topology.load(facts.clone()).expect("network should load"),
                    |mut runtime| {
                        runtime
                            .update(Fact::new(
                                "order",
                                "order-0",
                                json!({ "userId":"user-1", "active":true }),
                            ))
                            .expect("update should succeed");
                        black_box(runtime.matched().expect("network should settle"))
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
        let topology = Topology::from_json(&source, limits)
            .expect("benchmark topology with unrelated paths should compile");
        let facts = facts_with_unrelated_paths(count);
        unrelated.throughput(Throughput::Elements(1));
        unrelated.bench_with_input(
            BenchmarkId::new("network_update", count),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || topology.load(facts.clone()).expect("network should load"),
                    |mut runtime| {
                        runtime
                            .update(Fact::new(
                                "order",
                                "order-0",
                                json!({ "userId":"user-1", "active":true }),
                            ))
                            .expect("update should succeed");
                        black_box(runtime.matched().expect("network should settle"))
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }
    unrelated.finish();
}

fn cold(c: &mut Criterion, engine: &Engine, topology: &Topology) {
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
        cold.bench_with_input(BenchmarkId::new("network", size), &facts, |b, facts| {
            b.iter_batched(
                || facts.clone(),
                |facts| {
                    let runtime = topology.load(facts).expect("network should load");
                    black_box(runtime.matched().expect("network should settle"))
                },
                BatchSize::SmallInput,
            );
        });
    }
    cold.finish();
}

fn mutation(c: &mut Criterion, engine: &Engine, topology: &Topology) {
    let mut mutation = c.benchmark_group("lifecycle/mutation");
    configure(&mut mutation);
    for size in SIZES {
        let facts = facts(size);
        mutation.throughput(Throughput::Elements(1));
        mutation.bench_with_input(
            BenchmarkId::new("network_update", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || topology.load(facts.clone()).expect("network should load"),
                    |mut runtime| {
                        runtime
                            .update(Fact::new(
                                "order",
                                "order-0",
                                json!({ "userId": "user-1", "active": true }),
                            ))
                            .expect("update should succeed");
                        black_box(runtime.matched().expect("network should settle"))
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        mutation.bench_with_input(BenchmarkId::new("scan_update", size), &facts, |b, facts| {
            b.iter_batched(
                || {
                    let mut current = facts.clone();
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
        mutation.bench_with_input(
            BenchmarkId::new("network_retract", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || topology.load(facts.clone()).expect("network should load"),
                    |mut runtime| {
                        runtime
                            .retract("order", "order-0")
                            .expect("retract should succeed");
                        black_box(runtime.matched().expect("network should settle"))
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        mutation.bench_with_input(
            BenchmarkId::new("scan_retract", size),
            &facts,
            |b, facts| {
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
            },
        );
    }
    mutation.finish();
}

criterion_group!(benches, lifecycle);
criterion_main!(benches);
