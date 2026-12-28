//! A prefix of independent order references and a one-to-many line match.
use std::collections::HashMap;
use std::time::Instant;

use rules::{Cache, Compiler, Decision, Fact, Limits, error::Code};
use serde_json::{Value, json};

use super::{
    Profile, Result, check,
    metrics::{Meter, Run, latency},
    profile::Sample,
};

fn source(joins: usize) -> String {
    let mut patterns = vec![json!({"type":"order","as":"o"})];
    for n in 0..joins {
        let name = format!("ref{n}");
        patterns.push(json!({"type":name,"as":name,"where": format!("{name}.parent == o.id")}));
    }
    patterns.push(json!({"type":"line","as":"line","where":"line.parent == o.id"}));
    json!({
        "schemaVersion":"1.0","id":"orders","policy":"first",
        "rules":[{"id":"route","when":patterns,
            "then":[{"type":"invoke","name":"record","args":{"key":"{{o.request}}"}}]}]
    })
    .to_string()
}

fn facts(row: &Sample, key: usize) -> Vec<Fact> {
    let mut input = Vec::with_capacity(1 + row.joins + row.items);
    input.push(Fact::new("order", "order", json!({"request":key})));
    for n in 0..row.joins {
        input.push(Fact::new(
            format!("ref{n}"),
            format!("r{n}"),
            json!({"parent":"order"}),
        ));
    }
    for n in 0..row.items {
        input.push(Fact::new(
            "line",
            format!("l{n}"),
            json!({"parent":"order"}),
        ));
    }
    input
}

fn result<'a>(decision: &'a Decision, row: &Sample) -> Result<&'a Value> {
    let [command] = decision.commands.as_slice() else {
        return Err("expected one record command".into());
    };
    check(
        decision.stats.hits == row.items
            && decision.stats.selected == 1
            && command.name == "record"
            && command.bindings.len() == row.joins + 2
            && command
                .bindings
                .get("line")
                .is_some_and(|line| line.id == "l0"),
        "unexpected join result",
    )?;
    Ok(&command.args["key"])
}

pub fn wide(profile: &Profile) -> Result<Run> {
    let mut limits = Limits::default();
    limits.run.max_hits = profile.max_hits;
    let compiler = Compiler::with_limits(limits);
    let mut engines = HashMap::new();
    let mut meter = Meter::default();
    let mut rejected = Vec::new();
    for (key, row) in profile.iter().enumerate() {
        if let std::collections::hash_map::Entry::Vacant(slot) = engines.entry(row.joins) {
            slot.insert(compiler.compile(source(row.joins))?);
        }
        let start = Instant::now();
        let decision = engines[&row.joins].execute(facts(row, key));
        if row.items > profile.max_hits {
            let error = decision.err().ok_or("excess hits were accepted")?;
            check(
                error.code() == Code::ResourceLimitExceeded
                    && error.location().is_some_and(|p| p.path() == "hits")
                    && error.rule_id() == Some("route"),
                "unexpected rejection",
            )?;
            meter.rejected += 1;
            rejected.push(start.elapsed().as_nanos());
        } else {
            meter.commit(start, key, result(&decision?, row)?)?;
        }
    }
    meter.finish(
        "wide",
        profile.cycles(),
        json!({
            "max_joins":profile.iter().map(|s|s.joins).max(),
            "max_items":profile.iter().map(|s|s.items).max(),
            "rejected_ns":latency(rejected)
        }),
    )
}

pub fn cold(profile: &Profile) -> Result<Run> {
    let compiler = Compiler::new();
    let mut meter = Meter::default();
    let mut warm = Meter::default();
    for (key, row) in profile.iter().enumerate() {
        let definition = source(row.joins);
        let cache = Cache::new(1)?;
        let start = Instant::now();
        let first = compiler
            .compile_cached(definition.as_str(), &cache)?
            .execute(facts(row, key))?;
        meter.commit(start, key, result(&first, row)?)?;
        check(
            cache.len() == 1 && cache.bytes() > 0,
            "cold cache did not retain plan",
        )?;

        // Use a separate test sink to give both measurements the same boundary.
        let start = Instant::now();
        let again = compiler
            .compile_cached(definition.as_str(), &cache)?
            .execute(facts(row, key))?;
        warm.commit(start, key, result(&again, row)?)?;
        check(first == again, "cold and cached decisions differ")?;
    }
    let control = warm.finish("warm", profile.cycles(), Value::Null)?;
    meter.finish(
        "cold",
        profile.cycles(),
        json!({"warm_ns":control.latency_ns}),
    )
}
