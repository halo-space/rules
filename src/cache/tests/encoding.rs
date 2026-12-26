use serde_json::{Value, json};

use super::key;
use crate::{Cache, Compiler, Limits, error::Code};

fn check(input: Value) {
    let digest = key(input.clone()).digest;
    let mut canonical = input;
    canonical.sort_all_objects();
    let bytes = serde_json::to_vec(&canonical).expect("compact JSON");
    assert_eq!(digest.bytes, bytes.len());
    assert_eq!(digest.hash, *blake3::hash(&bytes).as_bytes());
}

#[test]
fn fragments_match_compact_json() {
    for n in [0, 1, 4093, 4094, 4095, 4096, 4097, 8192, 65536] {
        check(Value::String("x".repeat(n)));
        check(json!({
            "z": ["\\\"\n中".repeat(1025), "x".repeat(n), {"z":0, "a":[1.25, null]}],
            "a": {"$serde_json::private::Number":"21"},
            "tail": ["y".repeat(4096), true, false]
        }));
    }
    check(json!((0..32768).collect::<Vec<_>>()));
}

#[test]
fn failed_admission_does_not_refresh_an_entry() -> Result<(), crate::Error> {
    let source = |id| json!({"id":id,"schemaVersion":"1.0","rules":[]}).to_string();
    let mut limits = Limits::default();
    limits.compile.max_rule_bytes = source("a").len();
    let compiler = Compiler::with_limits(limits);
    let cache = Cache::new(2)?;
    let first = compiler.compile_cached(source("a"), &cache)?;
    let second = compiler.compile_cached(source("b"), &cache)?;
    let bytes = cache.bytes();
    let padded = source("a") + " ";
    let error = compiler.compile_cached(&padded, &cache).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error, compiler.compile(&padded).unwrap_err());
    assert_eq!(cache.bytes(), bytes);

    compiler.compile_cached(source("c"), &cache)?;
    let hot = compiler.compile_cached(source("b"), &cache)?;
    let cold = compiler.compile_cached(source("a"), &cache)?;
    assert!(std::ptr::eq(second.inspect().id, hot.inspect().id));
    assert!(!std::ptr::eq(first.inspect().id, cold.inspect().id));
    Ok(())
}
