use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use rules::benchmark::Lifecycle;
use rules::{Fact, Limits};
use serde_json::json;

const ORDERS: &str = r#"{
    "schemaVersion":"1.0", "id":"orders", "rules":[{
        "id":"active","when":[
            {"type":"user","as":"u"},
            {"type":"order","as":"o","where":"o.user == u.id && o.active"}
        ],"then":[]
    }]
}"#;

fn order(index: usize, active: bool) -> Fact {
    Fact::new(
        "order",
        index.to_string(),
        json!({"user":(index % 32).to_string(),"active":active}),
    )
}

fn orders(c: &mut Criterion) {
    let plan = Lifecycle::from_json(ORDERS, Limits::default()).expect("valid order plan");
    for stride in [2, 100] {
        let mut group = c.benchmark_group(format!("orders/stride{stride}"));
        for n in [100, 1_000] {
            let users = (0..32).map(|i| Fact::new("user", i.to_string(), json!({})));
            let input = users
                .chain((0..n).map(|i| order(i, i % stride == 0)))
                .collect::<Vec<_>>();
            let mut changed = input.clone();
            changed[32] = order(0, false);
            let load = || plan.load(input.clone()).expect("valid input");
            let mut state = load();
            assert_eq!(plan.scan(input.clone()), state.snapshot());
            state.update(order(0, false)).expect("existing order");
            assert_eq!(plan.scan(changed.clone()), state.snapshot());

            group.bench_function(BenchmarkId::new("scan", n), |b| {
                b.iter_batched(
                    || changed.clone(),
                    |facts| plan.scan(facts).expect("valid scan"),
                    BatchSize::PerIteration,
                );
            });
            group.bench_function(BenchmarkId::new("cold", n), |b| {
                b.iter_batched(
                    || changed.clone(),
                    |facts| {
                        plan.load(facts)
                            .expect("valid input")
                            .snapshot()
                            .expect("valid snapshot")
                    },
                    BatchSize::PerIteration,
                );
            });
            group.bench_function(BenchmarkId::new("update", n), |b| {
                b.iter_batched_ref(
                    || (load(), Some(order(0, false))),
                    |(state, change)| {
                        state
                            .update(change.take().expect("one change"))
                            .expect("existing order");
                        state.snapshot().expect("valid snapshot")
                    },
                    BatchSize::PerIteration,
                );
            });
        }
        group.finish();
    }
}

criterion_group!(benches, orders);
criterion_main!(benches);
