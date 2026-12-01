use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput};
use rules::Engine;

use super::fixture::{EXISTS, NOT, SIZES, configure, signal_facts};

pub(super) fn quantified(c: &mut Criterion) {
    let exists = Engine::from_json(EXISTS).expect("benchmark rule should compile");
    let not = Engine::from_json(NOT).expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/quantified_alpha");
    configure(&mut group);

    for size in SIZES {
        let exists_facts = signal_facts(size, true);
        let not_facts = signal_facts(size, false);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("exists_match_last", size),
            &exists_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(exists.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("not_no_match", size),
            &not_facts,
            |b, facts| {
                b.iter_batched(
                    || facts.clone(),
                    |facts| black_box(not.execute(facts).expect("benchmark should execute")),
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}
