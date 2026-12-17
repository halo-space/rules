use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use rules::{Engine, Fact};
use serde_json::json;

fn input() -> String {
    let mut values = vec![json!({"name":"p0", "value":1})];
    for index in 1..64 {
        values.push(json!({"name":format!("p{index}"), "expression":format!("p{} + 1", index-1)}));
    }
    json!({"schemaVersion":"1.0","id":"bench","payloads":values,"rules":[{
        "id":"check","when":[{"as":"o","type":"order","where":"o.amount >= p63"}],
        "then":[{"type":"event","event":"seen","payload":{"threshold":"{{p63}}"}}]
    }]})
    .to_string()
}

fn payloads(c: &mut Criterion) {
    let source = input();
    let compile = || Engine::from_json(black_box(&source)).expect("valid rule");
    let engine = compile();
    let fact = Fact::new("order", "one", json!({"amount": 100}));
    let run = || {
        engine
            .execute(black_box(fact.clone()))
            .expect("valid order")
    };
    assert_eq!(run().events[0].payload["threshold"], 64);
    c.bench_function("payloads/compile", |b| b.iter(compile));
    c.bench_function("payloads/once", |b| b.iter(run));
    c.bench_function("payloads/repeat32", |b| {
        b.iter(|| {
            for _ in 0..32 {
                black_box(run());
            }
        });
    });
}

criterion_group!(benches, payloads);
criterion_main!(benches);
