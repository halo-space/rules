//! Literal arrays, mixed operands and controls for the same execution boundary.
use serde_json::json;

use super::sample;

pub(super) fn run() {
    for bytes in [8, 262_144] {
        let data = json!({"text":"x".repeat(bytes)});
        for (label, condition, hits) in [
            ("equal", "[o.text,o.text] == [o.text,o.text]", 1),
            ("first", "[0,o.text] != [1,o.text]", 1),
            ("length", "[o.text] != [o.text,o.text]", 1),
            ("nested", "[[o.text],o.text] == [[o.text],o.text]", 1),
            ("in", "[o.text,o.text] in [[o.text,o.text]]", 1),
            ("scalar", "o.text == o.text", 1),
        ] {
            sample(&format!("{label}/{bytes}"), &data, condition, hits);
        }
    }

    let data = json!({"text":"x".repeat(32_768)});
    let wide = format!("[{}]", ["o.text"; 64].join(","));
    sample("wide", &data, &format!("{wide} == {wide}"), 1);

    let items: Vec<_> = (0..256).map(|i| json!({"id":i, "v":[i]})).collect();
    let data = json!({"rows":items});
    sample("objects", &data, "[o.rows,o.rows] == [o.rows,o.rows]", 1);

    for bytes in [8, 65_536] {
        let text = "x".repeat(bytes);
        let data = json!({"text":text,"a":[text,text],"b":[text,text]});
        for (label, condition) in [
            ("left", "[o.text,o.text] == o.a"),
            ("right", "o.a == [o.text,o.text]"),
            ("json", "o.a == o.b"),
        ] {
            sample(&format!("{label}/{bytes}"), &data, condition, 1);
        }
    }
}
