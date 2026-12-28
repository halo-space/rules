//! Stage completed cases until the final counts and report size are known.
mod buffer;
#[cfg(test)]
mod tests;

use std::io::{self, Write};

use crate::{Result, diff::preview};
use buffer::Buffer;

const LIMIT: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy)]
pub enum Mode {
    Check,
    Compare,
}

pub struct Report {
    rows: Buffer,
    first: Option<String>,
    total: usize,
    issues: usize,
}

impl Report {
    pub fn new() -> Self {
        Self::with_limit(LIMIT)
    }

    fn with_limit(limit: u64) -> Self {
        Self {
            rows: Buffer::new(limit),
            first: None,
            total: 0,
            issues: 0,
        }
    }

    /// The encoder returns the verdict even when the buffer only counts bytes.
    pub fn push(
        &mut self,
        name: &str,
        encode: impl FnOnce(&mut dyn Write) -> Result<bool>,
    ) -> Result<()> {
        let index = self.total;
        let location = || format!("cases[{index}] ({})", preview(Some(&name)));
        let issue = self
            .rows
            .push(index, encode)
            .map_err(|error| format!("report {}: {error}", location()))?;
        if self.rows.exceeded() && self.first.is_none() {
            self.first = Some(location());
        }
        self.total += 1;
        self.issues += usize::from(issue);
        Ok(())
    }

    pub fn finish(self, mode: Mode, mut out: impl Write) -> Result<bool> {
        let issues = self.issues;
        let other = self.total - issues;
        if let Some(first) = self.first {
            let label = match mode {
                Mode::Check => "failed",
                Mode::Compare => "changed",
            };
            return Err(format!(
                "report cases array exceeds {} bytes at {first} (actual {} bytes, {label}={issues}, total={}). Split the suite for complete details.",
                self.rows.limit(), self.rows.bytes(), self.total
            ).into());
        }
        let (mut rows, expected) = self.rows.reader()?;
        match mode {
            Mode::Check => write!(out, r#"{{"passed":{other},"failed":{issues},"cases":["#)?,
            Mode::Compare => write!(out, r#"{{"changed":{issues},"unchanged":{other},"cases":["#)?,
        }
        if io::copy(&mut rows, &mut out)? != expected {
            return Err("incomplete report storage".into());
        }
        out.write_all(b"]}\n")?;
        out.flush()?;
        Ok(issues == 0)
    }
}
