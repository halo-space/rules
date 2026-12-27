//! Equal objects and searches with identical shapes and different key orders.
use serde_json::{Value, json};

use super::{FACTS, rows};

fn object(keys: impl Iterator<Item = usize>) -> Value {
    Value::Object(keys.map(|i| (format!("k{i:02}"), json!(i))).collect())
}

pub(super) fn run() {
    let sorted = object(0..32);
    let reversed = object((0..32).rev());
    for (label, left, right) in [
        ("sorted", &sorted, &sorted),
        ("right", &reversed, &sorted),
        ("both", &reversed, &reversed),
    ] {
        rows(
            &format!("eq/{label}"),
            "r.a == r.b",
            &json!({"a":left,"b":right}),
            &Value::Null,
            FACTS,
        );
    }

    for len in [1, 16] {
        let item = |i| json!({"z":i, "a":i, "m":0});
        let items: Vec<_> = (0..len).map(item).collect();
        for (label, key, hits) in [
            ("first", 0, FACTS),
            ("last", len - 1, FACTS),
            ("miss", len, 0),
        ] {
            rows(
                &format!("in/{len}/{label}"),
                "r.key in r.items",
                &json!({"key":item(key),"items":items}),
                &Value::Null,
                hits,
            );
        }
    }
}
