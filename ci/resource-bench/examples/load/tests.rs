use std::time::Instant;

use serde_json::{Value, json};

use super::{
    Profile, Result, dependency,
    metrics::{self, Meter, Run},
    orders, switch,
};

fn sample() -> Value {
    json!({
        "origin":"synthetic","rounds":1,"width":2,"queue":1,"deadline_ms":30,"max_hits":2,
        "samples":[
            {"joins":2,"items":2,"burst":5,"delay_ms":1},
            {"joins":4,"items":3,"burst":1,"delay_ms":0}
        ]
    })
}

fn profile() -> Result<Profile> {
    Profile::parse(&sample().to_string())
}

fn report(run: Run) -> Value {
    serde_json::to_value(run).expect("serializable run")
}

#[test]
fn admit_only_bounded_distributions() {
    for (field, invalid) in [
        ("rounds", json!(5001)),
        ("queue", json!(4097)),
        ("width", json!(0)),
        ("deadline_ms", json!(0)),
        ("samples", json!([])),
        ("samples", json!([[1, 2, 3, 4]])),
        ("origin", json!("production")),
        ("payload", json!({"id":1})),
    ] {
        let mut input = sample();
        input[field] = invalid;
        assert!(Profile::parse(&input.to_string()).is_err(), "{field}");
    }
    for (field, invalid) in [
        ("items", 0),
        ("joins", 129),
        ("delay_ms", 1001),
        ("burst", 4097),
    ] {
        let mut input = sample();
        input["samples"][0][field] = json!(invalid);
        assert!(Profile::parse(&input.to_string()).is_err(), "{field}");
    }
    let mut data = sample();
    data["origin"] = json!("anonymized");
    assert!(Profile::parse(&data.to_string()).is_ok());
}

#[test]
fn tail_uses_nearest_rank_and_empty_has_no_latency() {
    assert!(metrics::latency(Vec::new()).is_none());
    let stats = metrics::latency((1..=101).rev().collect());
    assert_eq!(
        serde_json::to_value(stats).unwrap(),
        json!({"p50":51,"p95":96,"p99":100})
    );
}

#[test]
fn audit_detects_wrong_identity_unexpected_replay_and_missing_work() -> Result<()> {
    let mut sink = Meter::default();
    assert!(sink.commit(Instant::now(), 1, &json!(0)).is_err());
    sink.commit(Instant::now(), 1, &json!(1))?;
    assert!(sink.commit(Instant::now(), 1, &json!(1)).is_err());
    assert!(sink.finish("test", 2, Value::Null).is_err());
    Ok(())
}

#[test]
fn wide_checks_the_exact_hit_boundary_and_cold_uses_default_limits() -> Result<()> {
    let p = profile()?;
    let wide = report(orders::wide(&p)?);
    assert_eq!(wide["completed"], 1);
    assert_eq!(wide["reject_ppm"], 500_000);
    assert!(wide["detail"]["rejected_ns"]["p99"].is_number());
    let cold = report(orders::cold(&p)?);
    assert_eq!(cold["completed"], 2);
    assert!(cold["detail"]["warm_ns"]["p99"].is_number());
    Ok(())
}

#[test]
fn burst_rejects_excess_and_accepts_the_next_wave() -> Result<()> {
    let run = report(pollster::block_on(dependency::burst(&profile()?))?);
    assert_eq!(run["submitted"], 6);
    assert_eq!(run["backlog"], 1);
    assert_eq!(run["rejected"], 2);
    assert_eq!(run["writes"], 4);
    assert_eq!(run["reject_ppm"], 333_334);
    Ok(())
}

#[test]
fn deadlines_cancellation_and_transient_errors_end_before_recovery() -> Result<()> {
    let run = report(pollster::block_on(dependency::slow(&profile()?))?);
    assert_eq!(run["detail"]["cancellations"], 2);
    assert_eq!(run["detail"]["timeouts"], 2);
    assert_eq!(run["detail"]["retries"], 4);
    assert_eq!(run["writes"], 2);
    Ok(())
}

#[test]
fn rollback_drains_both_versions_and_replay_keeps_one_write() -> Result<()> {
    let run = report(pollster::block_on(switch::run(&profile()?))?);
    assert_eq!(run["detail"]["retired"], 2);
    assert_eq!(run["detail"]["drained"], 4);
    assert_eq!(run["writes"], 8);
    assert_eq!(run["suppressed"], 2);
    assert_eq!(run["duplicate_writes"], 0);
    Ok(())
}
