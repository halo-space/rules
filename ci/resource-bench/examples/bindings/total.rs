//! Many prefixes followed by one independent candidate per stage.
use std::hint::black_box;

use rules::{Compiler, Fact, Limits, error::Code};
use serde_json::json;

const ROWS: usize = 2_048;

pub(super) fn run() {
    let default = Limits::default().run.max_total_bindings;
    for patterns in [1, 64, 512, 1_024] {
        sample(patterns, default);
    }
    sample(1_024, 65_536);
    sample(1_024, ROWS * 1_024);
}

fn sample(patterns: usize, total: usize) {
    let mut when = vec![json!({"type":"line","as":"item"})];
    when.extend(
        (1..patterns).map(|i| json!({"type":"singleton","as":format!("a{i}"),"where":"true"})),
    );
    let mut facts = (0..ROWS)
        .map(|i| Fact::new("line", i.to_string(), json!({})))
        .collect::<Vec<_>>();
    facts.push(Fact::new("singleton", "s", json!({})));

    let mut limits = Limits::default();
    limits.run.max_total_bindings = total;
    let engine = Compiler::with_limits(limits)
        .compile(
            json!({"schemaVersion":"1.0","id":"test","policy":"first","rules":[
                {"id":"r","when":when,"then":[]}
            ]}),
        )
        .expect("valid binding workload");
    let path = format!("rules[0].when[{}]", total / ROWS);
    let run = || {
        let input = facts.clone();
        super::measure(|| {
            let result = engine.execute(black_box(input));
            if ROWS * patterns <= total {
                let decision = result.expect("within cumulative limit");
                assert_eq!(decision.stats.visits, ROWS + patterns - 1);
                assert_eq!(decision.stats.bindings, ROWS * patterns);
                assert_eq!(decision.stats.hits, ROWS);
                assert_eq!(decision.stats.selected, 1);
                drop(black_box(decision));
            } else {
                let error = result.expect_err("cumulative limit");
                assert_eq!(error.code(), Code::ResourceLimitExceeded);
                assert_eq!(error.path(), Some(path.as_str()));
                assert_eq!(error.location().unwrap().path(), "bindings");
            }
        })
    };
    run();
    let mut samples = std::array::from_fn::<_, 5, _>(|_| run());
    samples.sort_unstable();
    println!("total/{patterns}/{total}\t{:?}", samples[2]);
}
