use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput};
use rules::Engine;

use super::fixture::{ALPHA, SIZES, alpha_facts, configure};

pub(super) fn alpha_filter(c: &mut Criterion) {
    let engine = Engine::from_json(ALPHA).expect("benchmark rule should compile");
    let mut group = c.benchmark_group("matcher/alpha_filter");
    configure(&mut group);

    for size in SIZES {
        let facts = alpha_facts(size);
        group.throughput(Throughput::Elements(
            u64::try_from(size).expect("benchmark size should fit u64"),
        ));
        group.bench_with_input(BenchmarkId::from_parameter(size), &facts, |b, facts| {
            b.iter_batched(
                || facts.clone(),
                |facts| black_box(engine.execute(facts).expect("benchmark should execute")),
                BatchSize::SmallInput,
            );
        });
    }

    group.finish();
}
