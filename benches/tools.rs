use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use rules::{Compiler, Engine, Fact, Observer, Stats};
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

#[derive(Default)]
struct Counts {
    hits: usize,
    actions: usize,
    stats: Option<Stats>,
}

impl Observer for Counts {
    fn on_hit(&mut self, _: &str) {
        self.hits += 1;
    }

    fn on_action(&mut self, _: &str, _: usize) {
        self.actions += 1;
    }

    fn on_complete(&mut self, stats: &Stats) {
        self.stats = Some(*stats);
    }
}

fn tools(c: &mut Criterion) {
    let input = source("o.amount >= 100");
    let engine = Engine::build(&input).expect("valid rules");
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
    let observe = || {
        let mut counts = Counts::default();
        let decision = engine
            .execute_with_observer(black_box(order.clone()), &mut counts)
            .expect("valid order");
        (decision, counts)
    };
    let reject = || {
        engine
            .explain(black_box(vec![order.clone(), order.clone()]))
            .expect_err("duplicate identity")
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
    let (decision, counts) = observe();
    assert_eq!(counts.stats, Some(decision.stats));
    assert_eq!(counts.hits, decision.stats.selected);
    assert_eq!(counts.actions, decision.stats.actions);
    assert_eq!(run(), decision);
    assert_eq!(reject().steps.len(), 0);
    assert_eq!(run(), explain().decision);
    assert_eq!(run(), call());
    c.bench_function("tools/validate", |b| {
        b.iter(|| Compiler::new().validate(black_box(&input)).expect("valid"));
    });
    c.bench_function("tools/compile", |b| {
        b.iter(|| Engine::build(black_box(&input)).expect("valid"));
    });
    c.bench_function("tools/inspect", |b| b.iter(|| black_box(&engine).inspect()));
    c.bench_function("tools/execute", |b| b.iter(run));
    c.bench_function("tools/observe", |b| b.iter(observe));
    c.bench_function("tools/reject", |b| b.iter(reject));
    c.bench_function("tools/explain", |b| b.iter(explain));
    c.bench_function("tools/custom", |b| b.iter(call));
}

criterion_group!(benches, tools);
criterion_main!(benches);
