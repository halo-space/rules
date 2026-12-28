//! Bounded admission and fault injection around a real Flow component.
use std::future::pending;
use std::pin::pin;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::Relaxed},
};
use std::time::{Duration, Instant};

use flows::{
    Error, Message, Outcome, Registry, Runner,
    error::Code,
    run::{Cancellation, Options},
};
use futures_timer::Delay;
use futures_util::StreamExt;
use serde_json::json;

use super::{
    Profile, Result, check, completion,
    metrics::{Meter, Run, latency},
    suspend,
};

#[derive(Default)]
struct Gauge {
    active: AtomicUsize,
    peak: AtomicUsize,
    started: AtomicUsize,
}

struct Call(Arc<Gauge>);

impl Call {
    fn enter(gauge: Arc<Gauge>) -> Self {
        gauge.started.fetch_add(1, Relaxed);
        let n = gauge.active.fetch_add(1, Relaxed) + 1;
        gauge.peak.fetch_max(n, Relaxed);
        Self(gauge)
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, Relaxed);
    }
}

fn dependency(gauge: &Arc<Gauge>) -> Result<Runner> {
    let mut registry = Registry::new();
    let gauge = Arc::clone(gauge);
    registry.bind("lookup", [], move |_, message| {
        let gauge = Arc::clone(&gauge);
        Box::pin(async move {
            let _call = Call::enter(gauge);
            let request = message.payload();
            match request["mode"].as_str() {
                Some("stall") => pending().await,
                Some("fail") => Err(Error::new(Code::ComponentExecution, "unavailable")),
                Some("read") => {
                    let delay = request["delay"]
                        .as_u64()
                        .ok_or_else(|| Error::new(Code::InvalidMessage, "delay missing"))?;
                    Delay::new(Duration::from_millis(delay)).await;
                    Ok(Outcome::Complete(Message::new(request["key"].clone())))
                }
                _ => Err(Error::new(Code::InvalidMessage, "invalid probe")),
            }
        })
    })?;
    Ok(Runner::build(
        r#"{"id":"orders","entry":"fetch","nodes":[{"id":"fetch","kind":"lookup"}]}"#,
        &registry,
    )?)
}

fn request(key: usize, mode: &str, delay: u64) -> Message {
    Message::new(json!({"key":key,"mode":mode,"delay":delay}))
}

pub async fn burst(profile: &Profile) -> Result<Run> {
    let gauge = Arc::new(Gauge::default());
    let runner = dependency(&gauge)?;
    let options = Options::new().with_concurrency(profile.width.try_into()?);
    let mut meter = Meter::default();
    let mut submitted = 0;
    for row in profile.iter() {
        let arrival = Instant::now();
        let accepted = row.burst.min(profile.width + profile.queue);
        meter.backlog = meter.backlog.max(accepted.saturating_sub(profile.width));
        meter.rejected += row.burst - accepted;
        let inputs = (submitted..submitted + accepted).map(|i| request(i, "read", row.delay_ms));
        let mut stream = pin!(runner.batch(inputs, options.clone())?);
        let mut count = 0;
        while let Some(result) = stream.next().await {
            meter.commit(arrival, submitted + count, completion(&result?)?)?;
            count += 1;
        }
        check(
            count == accepted && gauge.active.load(Relaxed) == 0,
            "burst did not drain",
        )?;
        submitted += row.burst;
    }
    let peak = gauge.peak.load(Relaxed);
    check(
        peak <= profile.width && gauge.started.load(Relaxed) == submitted - meter.rejected,
        "concurrency or admission violated",
    )?;
    meter.finish(
        "burst",
        submitted,
        json!({"peak_active":peak,"waves":profile.cycles()}),
    )
}

fn fault(
    result: std::result::Result<flows::Output, Error>,
    code: Code,
    gauge: &Gauge,
) -> Result<()> {
    let error = result.err().ok_or("fault unexpectedly succeeded")?;
    check(
        error.code() == code && error.node() == Some("fetch") && error.step() == Some(1),
        "wrong fault or location",
    )?;
    check(
        gauge.active.load(Relaxed) == 0,
        "dependency still in flight",
    )
}

pub async fn slow(profile: &Profile) -> Result<Run> {
    let gauge = Arc::new(Gauge::default());
    let runner = dependency(&gauge)?;
    let mut meter = Meter::default();
    let mut timeouts = Vec::new();
    for (key, row) in profile.iter().enumerate() {
        // A cancelled probe is independent of the request retried below.
        let cancel = Cancellation::new();
        let options = Options::new().with_cancellation(cancel.clone());
        let mut probe = pin!(runner.run_with(request(key, "stall", 0), options));
        suspend(probe.as_mut())?;
        cancel.cancel();
        fault(probe.await, Code::Cancelled, &gauge)?;

        let start = Instant::now();
        let options =
            Options::new().with_deadline(start + Duration::from_millis(profile.deadline_ms));
        let expired = runner.run_with(request(key, "stall", 0), options).await;
        timeouts.push(start.elapsed().as_nanos());
        fault(expired, Code::DeadlineExceeded, &gauge)?;
        fault(
            runner.run(request(key, "fail", 0)).await,
            Code::ComponentExecution,
            &gauge,
        )?;
        let recovered = runner.run(request(key, "read", row.delay_ms)).await?;
        meter.commit(start, key, completion(&recovered)?)?;
    }
    let n = profile.cycles();
    check(
        gauge.active.load(Relaxed) == 0 && gauge.started.load(Relaxed) == n * 4,
        "not all dependency calls started and drained",
    )?;
    meter.finish(
        "slow",
        n,
        json!({"timeout_ns":latency(timeouts),"timeouts":n,
        "cancellations":n,"transient_errors":n,"retries":n*2}),
    )
}
