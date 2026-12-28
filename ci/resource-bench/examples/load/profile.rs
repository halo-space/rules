//! Admit only bounded counts and durations. Never load production payloads.
use serde::Deserialize;
use serde_json::Value;

use super::{Result, check};

pub const MAX_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    origin: String,
    rounds: usize,
    pub width: usize,
    pub queue: usize,
    pub deadline_ms: u64,
    pub max_hits: usize,
    samples: Vec<Sample>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub joins: usize,
    pub items: usize,
    pub burst: usize,
    pub delay_ms: u64,
}

impl Profile {
    pub fn parse(input: &str) -> Result<Self> {
        let data = rules::json::decode(input, MAX_BYTES)?;
        check(
            data.get("samples")
                .and_then(Value::as_array)
                .is_some_and(|rows| !rows.is_empty() && rows.iter().all(Value::is_object)),
            "samples must be a nonempty array of objects",
        )?;
        let p: Self = serde_json::from_value(data)?;
        check(
            matches!(p.origin.as_str(), "synthetic" | "anonymized"),
            "invalid profile origin",
        )?;
        check(
            (1..=16).contains(&p.width) && p.queue <= 4096,
            "invalid width or queue",
        )?;
        check((10..=1000).contains(&p.deadline_ms), "invalid deadline_ms")?;
        check((1..=100_000).contains(&p.max_hits), "invalid max_hits")?;
        check(
            (1..=10_000 / p.samples.len()).contains(&p.rounds),
            "expected 1..10000 cycles",
        )?;
        for row in &p.samples {
            check(
                (1..=128).contains(&row.joins) && (1..=8192).contains(&row.items),
                "invalid joins or items",
            )?;
            check(
                (1..=4096).contains(&row.burst) && row.delay_ms <= 1000,
                "invalid burst or delay_ms",
            )?;
        }
        check(
            p.iter().map(|row| row.burst).sum::<usize>() <= 1_000_000,
            "too many burst arrivals",
        )?;
        Ok(p)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Sample> {
        (0..self.rounds).flat_map(|_| &self.samples)
    }

    pub fn cycles(&self) -> usize {
        self.rounds * self.samples.len()
    }
}
