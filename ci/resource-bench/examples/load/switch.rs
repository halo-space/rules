//! Host-owned handle replacement with in-flight work on both revisions.
use std::future::poll_fn;
use std::pin::pin;
use std::sync::{Arc, Weak};
use std::task::Poll;
use std::time::Instant;

use flows::{Error, Message, Outcome, Output, Registry, Runner, error::Code};
use rules::{Cache, Compiler, Engine, Fact};
use serde_json::{Value, json};

use super::{
    Profile, Result, check, completion,
    metrics::{Meter, Run, latency},
    suspend,
};

fn build(cache: &Cache, revision: &'static str, predicate: &str) -> Result<(Runner, Weak<Engine>)> {
    let source = json!({"schemaVersion":"1.0","id":"orders","version":revision,
        "rules":[{"id":"route","when":[{"type":"order","as":"o","where":predicate}],
            "then":[{"type":"invoke","name":"record","args":{"key":"{{o.key}}","route":revision}}]}]
    });
    let engine = Arc::new(Compiler::new().compile_cached(source, cache)?);
    let retired = Arc::downgrade(&engine);
    let mut registry = Registry::new();
    registry.bind("evaluate", [], move |_, message| {
        let engine = Arc::clone(&engine);
        Box::pin(async move {
            let (data, _) = message.into_parts();
            // A controlled suspension, resumed explicitly after the swap.
            if data["hold"] == true {
                let mut ready = false;
                poll_fn(move |cx| {
                    if ready {
                        Poll::Ready(())
                    } else {
                        ready = true;
                        cx.waker().wake_by_ref();
                        Poll::Pending
                    }
                })
                .await;
            }
            let decision = engine
                .execute(Fact::new("order", "o", data))
                .map_err(|error| {
                    let code = if error.code() == rules::error::Code::ExpressionEvaluation
                        && error.rule_id() == Some("route")
                        && error.path() == Some("rules[0].when[0].where")
                    {
                        Code::ComponentExecution
                    } else {
                        Code::InvalidMessage
                    };
                    Error::new(code, error.to_string())
                })?;
            let [command] = decision.commands.as_slice() else {
                return Err(Error::new(Code::InvalidMessage, "missing command"));
            };
            Ok(Outcome::Complete(Message::new(json!({
                "version":decision.version, "route":command.args["route"], "key":command.args["key"]
            }))))
        })
    })?;
    let runner = Runner::build(
        r#"{"id":"review","entry":"eval","nodes":[{"id":"eval","kind":"evaluate"}]}"#,
        &registry,
    )?;
    Ok((runner, retired))
}

fn request(key: usize, divisor: usize) -> Message {
    Message::new(json!({"key":key,"divisor":divisor}))
}

fn held(key: usize) -> Message {
    Message::new(json!({"key":key,"divisor":1,"hold":true}))
}

fn result<'a>(out: &'a Output, expected: &str) -> Result<&'a Value> {
    let data = completion(out)?;
    check(
        data["version"] == expected && data["route"] == expected,
        "request changed versions",
    )?;
    Ok(&data["key"])
}

async fn cycle(
    active: &mut Runner,
    cache: &Cache,
    meter: &mut Meter,
    key: usize,
) -> Result<(u128, Weak<Engine>)> {
    let old = active.clone();
    let admitted = Instant::now();
    let mut old_run = pin!(old.run(held(key)));
    suspend(old_run.as_mut())?;

    let bad = Compiler::new()
        .compile_cached("{", cache)
        .err()
        .ok_or("bad build accepted")?;
    check(
        bad.code() == rules::error::Code::InvalidJson,
        "wrong compilation failure",
    )?;
    let probe = active.run(request(key, 1)).await?;
    check(
        result(&probe, "a")? == key,
        "failed build displaced active plan",
    )?;

    let (next, retired) = build(cache, "b", "1 / o.divisor > 0")?;
    let previous = std::mem::replace(active, next);
    let candidate = active.clone();
    let pending = Instant::now();
    let mut next_run = pin!(candidate.run(held(key + 1)));
    suspend(next_run.as_mut())?;

    let start = Instant::now();
    let ok = active.run(request(key + 2, 1)).await?;
    meter.commit(start, key + 2, result(&ok, "b")?)?;

    let canary = Instant::now();
    let error = active
        .run(request(key + 3, 0))
        .await
        .err()
        .ok_or("candidate fault missing")?;
    check(
        error.code() == Code::ComponentExecution
            && error.step() == Some(1)
            && error.node() == Some("eval"),
        "unexpected candidate error",
    )?;
    let rollback = Instant::now();
    *active = previous;
    cache.clear();
    let recovered = active.run(request(key + 3, 0)).await?;
    meter.commit(canary, key + 3, result(&recovered, "a")?)?;
    let elapsed = rollback.elapsed().as_nanos();

    check(
        cache.is_empty() && retired.upgrade().is_some(),
        "lost draining plan",
    )?;
    meter.commit(pending, key + 1, result(&next_run.await?, "b")?)?;
    meter.commit(admitted, key, result(&old_run.await?, "a")?)?;

    let replay = active.run(request(key + 2, 1)).await?;
    check(result(&replay, "a")? == key + 2, "replayed wrong request")?;
    meter.replay(key + 2)?;
    Ok((elapsed, retired))
}

pub async fn run(profile: &Profile) -> Result<Run> {
    let cache = Cache::new(1)?;
    let (mut active, _) = build(&cache, "a", "true")?;
    let mut meter = Meter::default();
    let mut rollbacks = Vec::new();
    let n = profile.cycles();
    for i in 0..n {
        let (elapsed, retired) = cycle(&mut active, &cache, &mut meter, i * 4).await?;
        check(
            retired.upgrade().is_none(),
            "candidate retained after drain",
        )?;
        rollbacks.push(elapsed);
    }
    meter.finish(
        "switch",
        4 * n,
        json!({"rollbacks":n,"rejected_builds":n,
        "retired":n,"drained":2*n,"rollback_ns":latency(rollbacks)}),
    )
}
