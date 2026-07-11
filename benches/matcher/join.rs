use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput};
use rules::Engine;

use super::fixture::{
    FALLBACK_NUMBER_JOIN, INDEXED_COMPOSITE_JOIN, INDEXED_NUMBER_JOIN,
    INDEXED_SINGLE_COMPONENT_JOIN, INDEXED_STRING_JOIN, SIZES, composite_join_facts, configure,
    number_join_facts, string_join_facts,
};

pub(super) fn beta_join(c: &mut Criterion) {
    let indexed_string =
        Engine::from_json(INDEXED_STRING_JOIN).expect("benchmark rule should compile");
    let indexed_number =
        Engine::from_json(INDEXED_NUMBER_JOIN).expect("benchmark rule should compile");
    let fallback_number =
        Engine::from_json(FALLBACK_NUMBER_JOIN).expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/beta_join");
    configure(&mut group);

    for size in SIZES {
        let string_facts = string_join_facts(size);
        let number_facts = number_join_facts(size);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("indexed_string", size),
            &string_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| {
                        black_box(
                            indexed_string
                                .execute(facts)
                                .expect("benchmark should execute"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("indexed_number", size),
            &number_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| {
                        black_box(
                            indexed_number
                                .execute(facts)
                                .expect("benchmark should execute"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("fallback_number", size),
            &number_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| {
                        black_box(
                            fallback_number
                                .execute(facts)
                                .expect("benchmark should execute"),
                        )
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

pub(super) fn composite_join(c: &mut Criterion) {
    let composite =
        Engine::from_json(INDEXED_COMPOSITE_JOIN).expect("benchmark rule should compile");
    let single =
        Engine::from_json(INDEXED_SINGLE_COMPONENT_JOIN).expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/composite_join");
    configure(&mut group);

    for size in SIZES {
        let facts = composite_join_facts(size);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("indexed_composite", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(composite.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("indexed_single_component", size),
            &facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(single.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}
