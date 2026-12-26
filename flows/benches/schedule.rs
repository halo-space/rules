use std::time::Duration;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use flows::{Emit, Error, Message, Outcome, Registry, Route, Runner, run::Options};
use futures_util::TryStreamExt;
use serde_json::json;

fn documents(delay: Duration) -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("split", ["next"], |_, message| {
        Box::pin(async move { Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)])) })
    })?;
    registry.bind("read", ["next"], move |ctx, message| {
        Box::pin(async move {
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let value = json!([ctx.id(), message.payload()]);
            Ok(Outcome::Emit(vec![Emit::new(
                Route::new("next")?,
                Message::new(value),
            )]))
        })
    })?;
    registry.bind("end", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let graph = json!({
        "id":"doc","entry":"split","strict":true,
        "nodes":[
            {"id":"split","kind":"split"},
            {"id":"text","kind":"read"},
            {"id":"tags","kind":"read"},
            {"id":"end","kind":"end","join":["text","tags"]}
        ],
        "edges":[
            {"from":"split","to":"text","route":"next"},
            {"from":"split","to":"tags","route":"next"},
            {"from":"text","to":"end","route":"next"},
            {"from":"tags","to":"end","route":"next"}
        ]
    });
    Runner::build(graph.to_string(), &registry)
}

fn schedule(c: &mut Criterion) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("local timer");
    for delay in [0, 2] {
        let runner = documents(Duration::from_millis(delay)).expect("valid plan");
        let mut group = c.benchmark_group(format!("schedule/delay{delay}"));
        for width in [1, 2] {
            let options = Options::new().with_concurrency(width.try_into().expect("positive"));
            let single = || {
                runtime
                    .block_on(runner.run_with(Message::new(0), options.clone()))
                    .expect("valid document")
            };
            let explain = || {
                runtime
                    .block_on(runner.explain(Message::new(0), options.clone()))
                    .expect("valid explanation")
            };
            let batch = || {
                let stream = runner
                    .batch((0..4).map(Message::new), options.clone())
                    .expect("valid window");
                runtime
                    .block_on(stream.try_collect::<Vec<_>>())
                    .expect("valid batch")
            };
            let output = single();
            assert_eq!(
                output.completions()[0].message().payload(),
                &json!([["text", 0], ["tags", 0]])
            );
            assert_eq!(batch()[0], output);
            if delay == 0 {
                let report = explain();
                assert_eq!(report.steps.len(), output.stats().steps);
                assert_eq!(report.output, output);
                group.bench_function(BenchmarkId::new("explain", width), |b| b.iter(explain));
            }
            group.bench_function(BenchmarkId::new("single", width), |b| b.iter(single));
            group.bench_function(BenchmarkId::new("batch4", width), |b| b.iter(batch));
        }
        group.finish();
    }
}

criterion_group!(benches, schedule);
criterion_main!(benches);
