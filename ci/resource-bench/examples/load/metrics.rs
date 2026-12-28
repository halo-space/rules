//! Measure successful logical requests and audit the simulated host's write log.
use std::collections::HashSet;
use std::time::Instant;

use serde::Serialize;
use serde_json::Value;

use super::{Result, check};

#[derive(Serialize)]
pub struct Latency {
    p50: u128,
    p95: u128,
    p99: u128,
}

pub fn latency(mut samples: Vec<u128>) -> Option<Latency> {
    if samples.is_empty() {
        return None;
    }
    samples.sort_unstable();
    let rank = |percent: usize| samples[(samples.len() * percent).div_ceil(100) - 1];
    Some(Latency {
        p50: rank(50),
        p95: rank(95),
        p99: rank(99),
    })
}

#[derive(Serialize)]
pub struct Run {
    name: &'static str,
    submitted: usize,
    completed: usize,
    rejected: usize,
    reject_ppm: u64,
    backlog: usize,
    pub(super) latency_ns: Option<Latency>,
    writes: usize,
    duplicate_writes: usize,
    suppressed: usize,
    detail: Value,
}

#[derive(Default)]
pub struct Meter {
    samples: Vec<u128>,
    seen: HashSet<usize>,
    log: Vec<usize>,
    suppressed: usize,
    pub backlog: usize,
    pub rejected: usize,
}

impl Meter {
    // This is a single-process test sink. Only the host owns replay policy.
    fn write(&mut self, key: usize) -> bool {
        if self.seen.insert(key) {
            self.log.push(key);
            true
        } else {
            self.suppressed += 1;
            false
        }
    }

    pub fn commit(&mut self, start: Instant, key: usize, result: &Value) -> Result<()> {
        check(
            result.as_u64() == Some(key as u64),
            "wrong request identity or order",
        )?;
        check(self.write(key), "unexpected replay")?;
        self.samples.push(start.elapsed().as_nanos());
        Ok(())
    }

    pub fn replay(&mut self, key: usize) -> Result<()> {
        check(!self.write(key), "replayed request wrote twice")
    }

    pub fn finish(self, name: &'static str, submitted: usize, detail: Value) -> Result<Run> {
        let completed = self.samples.len();
        let writes = self.log.len();
        let distinct = self.log.into_iter().collect::<HashSet<_>>().len();
        check(
            submitted > 0 && completed + self.rejected == submitted,
            "lost requests",
        )?;
        check(
            distinct == completed && writes == distinct,
            "write audit failed",
        )?;
        Ok(Run {
            name,
            submitted,
            completed,
            rejected: self.rejected,
            reject_ppm: (self.rejected as u64 * 1_000_000).div_ceil(submitted as u64),
            backlog: self.backlog,
            latency_ns: latency(self.samples),
            writes,
            duplicate_writes: writes - distinct,
            suppressed: self.suppressed,
            detail,
        })
    }
}
