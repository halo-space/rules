//! Keep a separate detail allowance per channel. Always flag omitted differences.
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;

use serde::Serialize;
use serde_json::Value;

use crate::Result;
use crate::diff::{field, preview};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Change<'a> {
    kind: &'static str,
    path: &'a str,
    rule_id: Option<&'a str>,
    before: String,
    after: String,
}

pub(super) struct Changes<'a> {
    out: &'a mut dyn Write,
    count: usize,
    truncated: bool,
    remaining: usize,
}

impl<'a> Changes<'a> {
    pub fn new(out: &'a mut dyn Write) -> Self {
        Self {
            out,
            count: 0,
            truncated: false,
            remaining: 0,
        }
    }

    pub fn any(&self) -> bool {
        self.count != 0
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }

    pub fn channel(&mut self) {
        self.remaining = 32;
    }

    // Call only for a known difference. Exactly 32 changes fit without loss.
    pub fn admit(&mut self) -> bool {
        self.truncated |= self.remaining == 0;
        self.remaining != 0
    }

    pub fn record<T: Serialize>(
        &mut self,
        path: &str,
        rule: Option<&str>,
        old: Option<&T>,
        new: Option<&T>,
    ) -> Result<()> {
        if !self.admit() {
            return Ok(());
        }
        self.remaining -= 1;
        if self.any() {
            self.out.write_all(b",")?;
        }
        self.count += 1;
        serde_json::to_writer(
            &mut self.out,
            &Change {
                kind: if old.is_none() {
                    "added"
                } else if new.is_none() {
                    "removed"
                } else {
                    "changed"
                },
                path,
                rule_id: rule,
                before: preview(old),
                after: preview(new),
            },
        )?;
        Ok(())
    }

    pub fn values(
        &mut self,
        path: &mut String,
        rule: Option<&str>,
        old: Option<&Value>,
        new: Option<&Value>,
    ) -> Result<()> {
        if old == new || !self.admit() {
            return Ok(());
        }
        let len = path.len();
        match (old, new) {
            (Some(Value::Object(a)), Some(Value::Object(b))) => {
                for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    field(path, key);
                    self.values(path, rule, a.get(key), b.get(key))?;
                    path.truncate(len);
                }
            }
            (Some(Value::Array(a)), Some(Value::Array(b))) => {
                for i in 0..a.len().max(b.len()) {
                    let _ = write!(path, "[{i}]");
                    self.values(path, rule, a.get(i), b.get(i))?;
                    path.truncate(len);
                }
            }
            _ => self.record(path, rule, old, new)?,
        }
        Ok(())
    }
}
