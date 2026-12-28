//! Keep a separate detail allowance per channel. Always flag omitted differences.
use std::collections::BTreeSet;
use std::fmt::Write;

use serde::Serialize;
use serde_json::Value;

use crate::diff::{field, preview};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Change {
    kind: &'static str,
    path: String,
    rule_id: Option<String>,
    before: String,
    after: String,
}

#[derive(Default, Serialize)]
pub(super) struct Changes {
    diffs: Vec<Change>,
    truncated: bool,
    #[serde(skip)]
    remaining: usize,
}

impl Changes {
    pub fn any(&self) -> bool {
        !self.diffs.is_empty()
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
    ) {
        if !self.admit() {
            return;
        }
        self.remaining -= 1;
        self.diffs.push(Change {
            kind: if old.is_none() {
                "added"
            } else if new.is_none() {
                "removed"
            } else {
                "changed"
            },
            path: path.to_owned(),
            rule_id: rule.map(str::to_owned),
            before: preview(old),
            after: preview(new),
        });
    }

    pub fn values(
        &mut self,
        path: &mut String,
        rule: Option<&str>,
        old: Option<&Value>,
        new: Option<&Value>,
    ) {
        if old == new || !self.admit() {
            return;
        }
        let len = path.len();
        match (old, new) {
            (Some(Value::Object(a)), Some(Value::Object(b))) => {
                for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    field(path, key);
                    self.values(path, rule, a.get(key), b.get(key));
                    path.truncate(len);
                }
            }
            (Some(Value::Array(a)), Some(Value::Array(b))) => {
                for i in 0..a.len().max(b.len()) {
                    let _ = write!(path, "[{i}]");
                    self.values(path, rule, a.get(i), b.get(i));
                    path.truncate(len);
                }
            }
            _ => self.record(path, rule, old, new),
        }
    }
}
