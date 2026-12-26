use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::json;

use super::{order, source};

#[test]
fn short_circuits_and_unused_vars_do_not_call_the_host() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    limits.compile.max_calls = 0;
    limits.run.max_calls = 0;
    limits.compile.max_call_bytes = 0;
    limits.run.max_call_bytes = 0;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("fail", 0, |_| panic!("unreachable callback"))?;
    let input = json!({"schemaVersion":"1.0","id":"lazy",
        "payloads":[{"name":"flag","expression":"true || fail()"}],
        "rules":[{"id":"keep","vars":[{"name":"unused","expression":"fail()"}],
            "when":[{"type":"order","as":"o","where":"exists(o.amount) && (flag || fail())"}],
            "then":[{"type":"assign","target":"o.skip","value":"false && fail()"}]}]});
    let engine = compiler.compile(input.to_string())?;
    assert_eq!(
        engine.explain(order())?.decision.facts[0].data["skip"],
        false
    );
    Ok(())
}

#[test]
fn calls_are_shared_across_matches_vars_and_all_action_forms()
-> Result<(), Box<dyn std::error::Error>> {
    let input = json!({"schemaVersion":"1.0","id":"shared","rules":[
        {"id":"other","when":[{"type":"order","as":"o","where":"copy(false)"}],"then":[]},
        {"id":"run","vars":[{"name":"v","expression":"copy(o.amount)"}],
         "when":[{"type":"order","as":"o","where":"v == 42 && v > 0"}],
         "then":[
             {"type":"assign","target":"o.score","value":"copy(o.amount)"},
             {"type":"event","event":"seen","payload":{"score":"{{copy(o.score)}}"}},
             {"type":"invoke","name":"send","args":{"body":"score={{copy(o.score)}}"}}
         ]}
    ]})
    .to_string();
    for max_calls in [4, 5] {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&calls);
        let mut limits = Limits::default();
        limits.run.max_calls = max_calls;
        let mut compiler = Compiler::with_limits(limits);
        compiler.register("copy", 1, move |args| {
            counter.fetch_add(1, Ordering::Relaxed);
            Ok(args[0].clone())
        })?;
        let engine = compiler.compile(&input)?;
        let result = engine.explain(order());
        assert_eq!(calls.load(Ordering::Relaxed), max_calls);
        if max_calls == 4 {
            let error = result
                .expect_err("fifth call must be denied before dispatch")
                .error;
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.path(), Some("rules[1].then[2].args.body"));
            assert_eq!(error.rule_id(), Some("run"));
        } else {
            let report = result?;
            assert_eq!(report.decision.commands[0].args["body"], "score=42");
            assert_eq!(report.decision, engine.execute(order())?);
            assert_eq!(calls.load(Ordering::Relaxed), 10);
        }
    }
    Ok(())
}

#[test]
fn compilation_and_parallel_runs_have_private_budgets() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.compile.max_calls = 1;
    limits.run.max_calls = 1;
    limits.compile.max_call_bytes = 2;
    limits.run.max_call_bytes = 2;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("copy", 1, |args| Ok(args[0].clone()))?;
    let mut input = json!({"schemaVersion":"1.0","id":"shared",
        "payloads":[{"name":"min","expression":"copy(42)"}],
        "rules":[{"id":"r","when":[{"type":"order","as":"o","where":"copy(o.amount) >= min"}],"then":[]} ]});
    compiler.validate(input.to_string())?;
    let engine = compiler.compile(input.to_string())?;
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                assert_eq!(
                    engine
                        .execute(order())
                        .expect("one permitted call")
                        .matched
                        .len(),
                    1
                );
            });
        }
    });
    input["payloads"]
        .as_array_mut()
        .expect("payload array")
        .push(json!({"name":"more","expression":"copy(min)"}));
    let error = compiler
        .compile(input.to_string())
        .expect_err("second payload call");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("payloads[1].expression"));
    Ok(())
}

#[test]
fn result_size_is_cumulative_and_checked_even_for_intermediate_values() -> Result<(), Error> {
    for max_call_bytes in [3, 4] {
        let mut limits = Limits::default();
        limits.run.max_call_bytes = max_call_bytes;
        let mut compiler = Compiler::with_limits(limits);
        compiler.register("copy", 1, |args| Ok(args[0].clone()))?;
        let engine = compiler.compile(source("copy(copy(o.amount)) == 42"))?;
        let result = engine.execute(order());
        if max_call_bytes == 3 {
            let error = result.expect_err("two results need four bytes");
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(
                error.location().expect("budget").path(),
                "function result bytes"
            );
        } else {
            assert_eq!(result?.matched.len(), 1);
        }
    }
    let mut limits = Limits::default();
    limits.run.max_value_depth = 3;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("deep", 0, |_| Ok(json!([[[[1]]]])))?;
    let error = compiler
        .compile(source("deep()"))?
        .execute(order())
        .expect_err("deep result");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(
        error.location().expect("budget").path(),
        "function result depth"
    );
    Ok(())
}

#[test]
fn joins_charge_only_reached_callbacks() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    limits.compile.max_calls = 1;
    limits.run.max_calls = 1;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("paid", 1, |args| Ok(args[0].clone()))?;
    let input = json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":"matched","when":[{"type":"order","as":"o"},
          {"type":"payment","as":"p","where":"p.order == o.id && paid(p.valid)"}],
        "then":[]
    }]});
    let engine = compiler.compile(input.to_string())?;
    let other = Fact::new("payment", "x", json!({"order":"other","valid":true}));
    let matched = Fact::new("payment", "y", json!({"order":"a","valid":true}));
    let report = engine.explain(vec![order(), other, matched])?;
    assert_eq!(report.rules[0].patterns[1].candidates, 2);
    assert_eq!(report.rules[0].hits, 1);
    Ok(())
}
