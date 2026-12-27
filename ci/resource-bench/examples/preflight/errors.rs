//! Separate the cost of rejecting borrowed facts from shipping the diagnostic.
use std::hint::black_box;

use flows::{Message, Registry, Runner, decision};
use pollster::block_on;
use rules::{Compiler, Engine, Fact, Limits, error::Code};
use serde_json::{Value, json};

use super::meter;

fn measure<T>(run: impl Fn() -> T) -> (u64, usize) {
    drop(black_box(run()));
    let mut samples = std::array::from_fn::<_, 9, _>(|_| {
        meter::reset();
        let result = black_box(run());
        let alloc = meter::snapshot();
        drop(result);
        (alloc.calls, alloc.peak_bytes)
    });
    samples.sort_unstable();
    samples[samples.len() / 2]
}

fn sample(engine: &Engine, runner: &Runner, name: &str, facts: &[Fact], code: Code) {
    let check = || engine.check(black_box(facts)).expect_err("rejected input");
    let error = check();
    assert_eq!(error.code(), code);
    let message = Message::new(serde_json::to_value(facts).unwrap());
    let flow = block_on(runner.run(message)).expect_err("decision error");
    assert_eq!(flow.info().source(), Some(&error.info()));

    let rule_wire = || serde_json::to_vec(&error.info()).unwrap();
    let flow_wire = || serde_json::to_vec(&flow.info()).unwrap();
    for (stage, bytes, (calls, peak)) in [
        ("check", error.message().len(), measure(check)),
        ("rule", rule_wire().len(), measure(rule_wire)),
        ("flow", flow_wire().len(), measure(flow_wire)),
    ] {
        println!("{name}/{stage}\t{bytes}\t{calls}\t{peak}");
    }
}

pub(super) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    limits.run.max_input_bytes = 1024;
    let compiler = Compiler::with_limits(limits);
    let rules = json!({"schemaVersion":"1.0","id":"orders","rules":[]});
    let engine = compiler.compile(rules.clone())?;
    let mut registry = Registry::new();
    registry.register(decision::KIND, decision::Factory::new(compiler))?;
    let runner = Runner::build(
        json!({"id":"flow","entry":"check","nodes":[
            {"id":"check","kind":"decision","config":{"rules":rules}}
        ]}),
        &registry,
    )?;

    println!("case\tbytes\tcalls\tpeak_bytes");
    for size in [16, 64, 65, 1024 * 1024] {
        let text = "x".repeat(size);
        sample(
            &engine,
            &runner,
            &format!("data/{size}"),
            &[Fact::new("order", &text, Value::Null)],
            Code::InvalidFact,
        );
        for (field, kind, id) in [("id", "order", text.as_str()), ("type", text.as_str(), "a")] {
            let fact = Fact::new(kind, id, json!({}));
            sample(
                &engine,
                &runner,
                &format!("{field}/{size}"),
                &[fact.clone(), fact],
                Code::DuplicateFactId,
            );
        }
    }
    Ok(())
}
