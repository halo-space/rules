//! Repeated references keep the input small while the logical list grows.
use serde_json::{Value, json};

use super::sample;

pub(super) fn run() {
    for (name, width, bytes) in [("small", 4, 8), ("wide", 64, 32_768)] {
        let data = json!({"key":"a".repeat(bytes),"other":"b".repeat(bytes)});
        positions(name, &data, width, "o.key", "o.other");
    }
    let data = json!({"key":["a".repeat(8192)],"other":"b".repeat(8192)});
    positions("nested", &data, 64, "o.key", "[o.other]");

    let data = json!({"key": {"v":1}, "other":{"v":0}});
    positions("object", &data, 64, "o.key", "o.other");
}

fn positions(name: &str, data: &Value, width: usize, hit: &str, miss: &str) {
    for (position, index) in [("first", 0), ("last", width - 1), ("miss", width)] {
        let mut fields = vec![miss; width];
        if let Some(item) = fields.get_mut(index) {
            *item = hit;
        }
        let list = format!("[{}]", fields.join(","));
        let found = index < width;
        for (op, condition, matches) in [
            ("in", format!("o.key in {list}"), found),
            ("not", format!("o.key not in {list}"), !found),
            ("contains", format!("list.contains({list}, o.key)"), found),
        ] {
            sample(
                &format!("literal/{name}/{position}/{op}"),
                data,
                &condition,
                usize::from(matches),
            );
        }
    }
}
