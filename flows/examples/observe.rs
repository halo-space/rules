//! Observe dispatch and diagnose the failing rule without storing any messages.
use std::sync::Arc;

use flows::{
    Context, Error, Message, Observer, Plan, Registry, Route, Runner, decision, observer::Call,
    run::Options,
};
use serde_json::json;

struct Log;

impl Observer for Log {
    fn on_start(&self, call: Call<'_>) {
        println!("start {} {}", call.step, call.node);
    }

    fn on_finish(&self, call: Call<'_>, result: Result<(), &Error>) {
        println!("finish {} ok={}", call.step, result.is_ok());
    }

    fn on_route(&self, call: Call<'_>, route: &Route, targets: usize) {
        println!("dispatch {} {route} targets={targets}", call.step);
    }

    fn on_error(&self, _item: Option<usize>, error: &Error) {
        println!("failed {error}");
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rules = json!({"id":"prices","schemaVersion":"1.0","rules":[{
        "id":"price","when":[{"type":"order","as":"o"}],
        "then":[{"type":"event","event":"priced","payload":{"detail":[{"price":"{{o.total / o.qty}}"}]}}]
    }]});
    let graph = json!({"id":"checkout","entry":"price","nodes":[
        {"id":"price","kind":"decision","config":{"rules":rules}}
    ]});
    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    let runner = Runner::new(Plan::from_value(graph, &registry)?);
    let options = Options::new().with_observer(Arc::new(Log));
    let order =
        |qty| Message::new(json!([{"type":"order","id":"a","data":{"total":20,"qty":qty}}]));
    let report = pollster::block_on(runner.explain(Context::new(), order(2), options.clone()))?;
    assert_eq!(
        report.output.completions()[0].message().payload()["events"][0]["ruleId"],
        "price"
    );

    let failure = pollster::block_on(runner.explain(Context::new(), order(0), options))
        .expect_err("zero quantity");
    assert_eq!(failure.steps, report.steps);
    let cause = std::error::Error::source(&failure.error)
        .and_then(|error| error.downcast_ref::<rules::Error>())
        .expect("rule error");
    assert_eq!(
        cause.path(),
        Some("rules[0].then[0].payload.detail[0].price")
    );
    Ok(())
}
