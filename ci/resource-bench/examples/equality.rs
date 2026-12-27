//! Compare fixed rule workloads. Enable `alloc` to count calls instead of timing.
use std::hint::black_box;

use rules::{Engine, Fact};
use serde_json::{Value, json};

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

#[path = "equality/objects.rs"]
mod objects;

const FACTS: usize = 128;
const SAMPLES: usize = 31;

#[cfg(feature = "alloc")]
fn measure(run: impl FnOnce()) -> u128 {
    meter::reset();
    run();
    u128::from(meter::snapshot().calls)
}

#[cfg(not(feature = "alloc"))]
fn measure(run: impl FnOnce()) -> u128 {
    let start = std::time::Instant::now();
    run();
    start.elapsed().as_nanos()
}

fn case(name: &str, predicate: &str, key: &Value, rhs: &Value, hits: usize) {
    rows(name, predicate, &json!({"key":key}), rhs, hits);
}

fn rows(name: &str, predicate: &str, row: &Value, rhs: &Value, hits: usize) {
    let engine = Engine::build(json!({
        "schemaVersion":"1.0", "id":"equality",
        "payloads":[{"name":"rhs", "value":rhs}],
        "rules":[{"id":"check", "when":[{"type":"row", "as":"r", "where":predicate}], "then":[]}]
    }))
    .expect("valid benchmark rule");
    let facts: Vec<_> = (0..FACTS)
        .map(|i| Fact::new("row", i.to_string(), row.clone()))
        .collect();
    let run = |input| {
        let result = engine
            .execute(black_box(input))
            .expect("valid benchmark input");
        assert_eq!(result.stats.visits, FACTS, "{name}");
        assert_eq!(result.matched.len(), hits, "{name}");
        black_box(result);
    };
    for _ in 0..3 {
        run(facts.clone());
    }
    let mut samples = [0; SAMPLES];
    for sample in &mut samples {
        let input = facts.clone();
        *sample = measure(|| run(input));
    }
    samples.sort_unstable();
    println!("{name}\t{}", samples[SAMPLES / 2]);
}

fn main() {
    let metric = if cfg!(feature = "alloc") {
        "calls"
    } else {
        "ns"
    };
    println!("case\t{metric}");
    if std::env::args().nth(1).as_deref() == Some("objects") {
        objects::run();
        return;
    }
    for (name, key) in [
        ("null", Value::Null),
        ("bool", json!(true)),
        ("number", json!(7)),
        ("text", json!("paid")),
        ("object", json!({"items":[1, 2]})),
    ] {
        case(&format!("eq/{name}"), "r.key == rhs", &key, &key, FACTS);
    }
    case("eq/miss", "r.key == rhs", &json!(7), &json!(8), 0);
    for size in [0, 1, 8, 64, 256, 4096] {
        let list = Value::Array((0..size).map(Value::from).collect());
        let search = |label, key, hits| {
            case(
                &format!("in/{size}/{label}"),
                "r.key in rhs",
                &json!(key),
                &list,
                hits,
            );
        };
        search("miss", size, 0);
        if size > 0 {
            search("first", 0, FACTS);
        }
        if size > 1 {
            search("last", size - 1, FACTS);
        }
        if size == 256 {
            case("not_in/256/first", "r.key not in rhs", &json!(0), &list, 0);
            case(
                "in/nested/first",
                "r.key in rhs.items",
                &json!(0),
                &json!({"items":list}),
                FACTS,
            );
            rows(
                "in/fact/first",
                "r.key in r.items",
                &json!({"key":0,"items":list}),
                &Value::Null,
                FACTS,
            );
        }
        if size == 64 {
            case("not_in/64", "r.key not in rhs", &json!(size), &list, FACTS);
            case(
                "contains/64",
                "list.contains(rhs, r.key)",
                &json!(size),
                &list,
                0,
            );
        }
    }
    let objects = Value::Array((0..16).map(|i| json!({"items":[i, 0]})).collect());
    case(
        "in/objects/last",
        "r.key in rhs",
        &json!({"items":[15,0]}),
        &objects,
        FACTS,
    );
}
