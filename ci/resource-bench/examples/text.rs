//! Measure rejection before parsing, with the original text already allocated.
use std::hint::black_box;

use flows::{Registry, Runner};
use rules::{Cache, Compiler, json};

#[path = "../src/meter.rs"]
mod meter;

const MAX: usize = 256;

fn sample(name: &str, bytes: usize, reject: impl Fn()) {
    reject();
    let mut samples = std::array::from_fn::<_, 9, _>(|_| {
        meter::reset();
        reject();
        let alloc = meter::snapshot();
        (alloc.calls, alloc.peak_bytes)
    });
    samples.sort_unstable();
    let (calls, peak) = samples[samples.len() / 2];
    println!("{name}\t{bytes}\t{calls}\t{peak}");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = rules::Limits::default();
    limits.compile.max_rule_bytes = MAX;
    let compiler = Compiler::with_limits(limits);
    let cache = Cache::new(1)?;
    let registry = Registry::new();
    let mut limits = flows::Limits::default();
    limits.compile.max_definition_bytes = MAX;
    println!("case\tbytes\tcalls\tpeak_bytes");
    for bytes in [1024, 8 * 1024 * 1024] {
        let text = " ".repeat(bytes);
        let size = bytes.to_string();
        sample("decode", bytes, || {
            let error = json::decode(black_box(&text), MAX).unwrap_err();
            assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
            assert!(error.message().contains(&size));
        });
        sample("rules", bytes, || {
            let error = compiler.compile(black_box(text.as_str())).unwrap_err();
            assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
            assert!(error.message().contains(&size));
        });
        sample("cache", bytes, || {
            let error = compiler
                .compile_cached(black_box(&text), &cache)
                .unwrap_err();
            assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
            assert!(error.message().contains(&size));
        });
        sample("flow", bytes, || {
            let error =
                Runner::build_with(black_box(text.as_str()), &registry, limits).unwrap_err();
            assert_eq!(error.code(), flows::error::Code::ResourceLimitExceeded);
            assert!(error.message().contains(&size));
        });
    }
    assert!(cache.is_empty());
    Ok(())
}
