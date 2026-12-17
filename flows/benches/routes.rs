use std::hint::black_box;
use std::sync::Arc;

use criterion::{Criterion, criterion_group, criterion_main};
use flows::{
    BoxFuture, Component, Emit, Error, Factory, Message, Outcome, Plan, Registry, Route, Runner,
    flow::Context,
};
use serde_json::{Value, json};

struct Build;
struct Step(Vec<Route>);

impl Factory for Build {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let routes = if config == "source" {
            (0..128)
                .map(|id| Route::new(format!("r{id}")))
                .collect::<Result<_, _>>()?
        } else {
            Vec::new()
        };
        Ok(Arc::new(Step(routes)))
    }
}

impl Component for Step {
    fn routes(&self) -> &[Route] {
        &self.0
    }
    fn execute<'a>(&'a self, _: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            Ok(match self.0.last() {
                Some(route) => Outcome::Emit(vec![Emit::new(route.clone(), message)]),
                None => Outcome::Complete(message),
            })
        })
    }
}

fn routes(c: &mut Criterion) {
    let mut registry = Registry::new();
    registry.register("test", Build).expect("valid component");
    let edges: Vec<_> = (0..128)
        .map(|id| json!({"from":"a","to":"b","route":format!("r{id}")}))
        .collect();
    let input = json!({"id":"routes","entry":"a","nodes":[
        {"id":"a","kind":"test","config":"source"},{"id":"b","kind":"test"}
    ],"edges":edges})
    .to_string();
    let compile = || Plan::from_json(black_box(&input), &registry).expect("valid graph");
    let runner = Runner::new(compile());
    let run = || pollster::block_on(runner.run(black_box(Message::new(1)))).expect("valid run");
    assert_eq!(run().steps(), 2);
    c.bench_function("routes/compile", |b| b.iter(compile));
    c.bench_function("routes/once", |b| b.iter(run));
    c.bench_function("routes/repeat32", |b| {
        b.iter(|| {
            for _ in 0..32 {
                black_box(run());
            }
        });
    });
}

criterion_group!(benches, routes);
criterion_main!(benches);
