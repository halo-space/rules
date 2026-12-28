//! Compare live operand budgets in static preparation and independent executions.
use std::hint::black_box;

use rules::{Compiler, Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

#[cfg(feature = "alloc")]
#[path = "../src/meter.rs"]
mod meter;

const MIB: usize = 1024 * 1024;

fn measure(label: &str, expected: bool, run: impl Fn() -> Result<(), Error>) {
    let check = || match run() {
        Ok(()) => assert!(expected, "{label}"),
        Err(error) => {
            assert!(!expected, "{label}: {error}");
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.location().unwrap().path(), "pending bytes");
        }
    };
    check();
    #[cfg(feature = "alloc")]
    {
        meter::reset();
        check();
        let alloc = meter::snapshot();
        println!("{label}\t{expected}\t{}\t{}", alloc.calls, alloc.peak_bytes);
    }
    #[cfg(not(feature = "alloc"))]
    {
        let mut samples = std::array::from_fn::<_, 9, _>(|_| {
            let start = std::time::Instant::now();
            check();
            start.elapsed().as_nanos()
        });
        samples.sort_unstable();
        println!("{label}\t{expected}\t{}", samples[4]);
    }
}

fn compile(limits: Limits, name: &str, levels: usize, bytes: usize) {
    let compiler = Compiler::with_limits(limits);
    let expr = (0..levels).fold("0".to_owned(), |inner, _| {
        format!("list.length([string.upper(text),{inner}])")
    });
    let source = json!({"schemaVersion":"1.0","id":"static",
        "payloads":[{"name":"text","value":"x".repeat(bytes-2)},
                    {"name":"n","expression":expr}],
        "rules":[{"id":"check","when":[{"type":"order","as":"o","where":"n == 2"}],"then":[]}]
    })
    .to_string();
    measure(
        &format!("compile/{name}"),
        levels * bytes <= limits.compile.max_pending_bytes,
        || {
            drop(black_box(compiler.compile(source.as_str())?));
            Ok(())
        },
    );
}

fn execute(limits: Limits, name: &str, condition: &str, vars: &[Value], text: &str, held: usize) {
    let engine = Compiler::with_limits(limits).compile(json!({
        "schemaVersion":"1.0","id":"run","rules":[{
            "id":"check","vars":vars,"when":[{"type":"order","as":"o","where":condition}],"then":[]
        }]
    })).unwrap();
    let fact = Fact::new("order", "a", json!({"text":text,"amount":42}));
    measure(
        &format!("run/{name}"),
        held <= limits.run.max_pending_bytes,
        || {
            let output = engine.execute(black_box(fact.clone()))?;
            assert_eq!(output.stats.hits, 1);
            Ok(())
        },
    );
}

fn chain(limits: Limits, name: &str, levels: usize, bytes: usize) {
    let mut vars = vec![json!({"name":"v0","expression":"0"})];
    for i in 1..=levels {
        let expr = format!("list.length([string.upper(o.text),v{}])", i - 1);
        vars.push(json!({"name":format!("v{i}"),"expression":expr}));
    }
    execute(
        limits,
        name,
        &format!("v{levels} == 2"),
        &vars,
        &"x".repeat(bytes - 2),
        levels * bytes,
    );
}

fn main() {
    let base = Limits::default();
    compile(base, "small", 3, 32);
    chain(base, "small", 3, 32);
    execute(base, "numeric", "o.amount + 1 > o.amount", &[], "", 2);
    execute(
        base,
        "borrowed",
        "o.text == o.text",
        &[],
        &"x".repeat(64 * 1024),
        0,
    );
    execute(
        base,
        "owned",
        "string.upper(o.text) != o.text",
        &[],
        &"x".repeat(64 * 1024),
        64 * 1024 + 2,
    );
    compile(base, "normal", 12, MIB);
    chain(base, "normal", 24, MIB);
    compile(base, "deep", 24, MIB);
    chain(base, "deep", 80, MIB);

    #[cfg(feature = "alloc")]
    for mib in [8, 16, 32, 64, 0] {
        let mut limits = base;
        let max = if mib == 0 { usize::MAX } else { mib * MIB };
        limits.compile.max_pending_bytes = max;
        limits.run.max_pending_bytes = max;
        let label = if mib == 0 {
            "off".to_owned()
        } else {
            format!("{mib}MiB")
        };
        compile(limits, &label, 24, MIB);
        chain(limits, &label, 80, MIB);
    }
}
