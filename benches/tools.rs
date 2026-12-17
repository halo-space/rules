use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use rules::{Compiler, Engine, Fact};
use serde_json::json;

fn source(condition: &str) -> String {
    let rules: Vec<_> = (0..32)
        .map(|index| {
            json!({
                "id":format!("r{index}"), "rank":index,
                "when":[{"type":"order","as":"o","where":condition}],
                "then":[{"type":"event","event":"review","payload":{"id":"{{o.id}}"}}]
            })
        })
        .collect();
    json!({"schemaVersion":"1.0","id":"sample","policy":"first","rules":rules}).to_string()
}

fn tools(c: &mut Criterion) {
    let input = source("o.amount >= 100");
    let engine = Engine::from_json(&input).expect("valid rules");
    let mut compiler = Compiler::new();
    compiler
        .register("large", 1, |args| {
            let amount = args[0].as_u64().ok_or("expected amount")?;
            Ok(json!(amount >= 100))
        })
        .expect("valid function");
    let custom = compiler
        .compile(source("large(o.amount)"))
        .expect("valid rules");
    let order = Fact::new("order", "one", json!({"amount": 120}));
    let run = || {
        engine
            .execute(black_box(order.clone()))
            .expect("valid order")
    };
    let explain = || {
        engine
            .explain(black_box(order.clone()))
            .expect("valid order")
    };
    let call = || {
        custom
            .execute(black_box(order.clone()))
            .expect("valid order")
    };
    assert_eq!(run(), explain().decision);
    assert_eq!(run(), call());
    c.bench_function("tools/validate", |b| {
        b.iter(|| Engine::validate(black_box(&input)).expect("valid"));
    });
    c.bench_function("tools/compile", |b| {
        b.iter(|| Engine::from_json(black_box(&input)).expect("valid"));
    });
    c.bench_function("tools/inspect", |b| b.iter(|| black_box(&engine).inspect()));
    c.bench_function("tools/execute", |b| b.iter(run));
    c.bench_function("tools/explain", |b| b.iter(explain));
    c.bench_function("tools/custom", |b| b.iter(call));
}

criterion_group!(benches, tools);
criterion_main!(benches);
