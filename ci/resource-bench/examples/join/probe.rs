//! Sample the first prefix just before and after its Alpha work in a separate run.
use std::sync::{Arc, Mutex};

use rules::Compiler;
use serde_json::Value;

use super::{Case, GROUPS, ROWS, meter};

pub(super) fn retained(case: Case, alphas: &str) -> usize {
    let readings = Arc::new(Mutex::new(Vec::with_capacity(2)));
    let samples = Arc::clone(&readings);
    let mut compiler = Compiler::new();
    compiler
        .register("sample", 0, move |_| {
            samples.lock().expect("readings").push(meter::live());
            Ok(Value::Bool(true))
        })
        .expect("register sampler");
    let last = match case {
        Case::Scan(_) => ROWS - 1,
        Case::Bucket => ROWS - GROUPS,
    };
    // Both guards are Join predicates. Neither adds an Alpha cache entry.
    let condition = format!(
        "(a.id != '0' || b.id != '0' || sample()) && {alphas} && \
         (a.id != '0' || b.id != '{last}' || sample())"
    );
    let engine = compiler.compile(case.rule(&condition)).expect("probe rule");
    let output = engine.execute(case.facts()).expect("probe input");
    assert_eq!(output.stats.visits, case.visits());
    assert_eq!(output.stats.hits, 0);
    let readings = readings.lock().expect("readings");
    let [start, end] = readings.as_slice() else {
        panic!("expected exactly two samples");
    };
    end - start
}
