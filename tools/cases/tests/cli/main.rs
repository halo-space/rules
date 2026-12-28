use std::fs;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

mod admission;
mod compare;
mod coverage;
mod errors;
mod numbers;
mod outputs;
mod reports;

const RULES: &str = include_str!("../../orders/rules.json");
const CASES: &str = include_str!("../../orders/cases.json");

fn orders() -> Value {
    serde_json::from_str(CASES).expect("valid orders suite")
}

fn invoke(source: &str, suite: &str) -> Output {
    launch(source, Mode::Check, suite)
}

#[derive(Clone, Copy)]
enum Mode<'a> {
    Check,
    Compare(&'a str),
    Coverage,
}

fn launch(source: &str, mode: Mode<'_>, suite: &str) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("halo-cases-{}-{id}", std::process::id()));
    fs::create_dir(&dir).expect("unique temporary folder");
    let rules = dir.join("rules.json");
    let cases = dir.join("cases.json");
    fs::write(&rules, source).expect("rule file");
    fs::write(&cases, suite).expect("case file");
    let mut command = Command::new(env!("CARGO_BIN_EXE_halo-cases"));
    match mode {
        Mode::Check => command.arg(rules),
        Mode::Coverage => command.arg("coverage").arg(rules),
        Mode::Compare(text) => {
            let file = dir.join("candidate.json");
            fs::write(&file, text).expect("candidate file");
            command.arg("compare").arg(rules).arg(file)
        }
    };
    let result = command.arg(cases).output();
    fs::remove_dir_all(dir).expect("remove only this test's files");
    result.expect("run halo-cases")
}

fn report(source: &str, suite: &Value, failed: usize) -> Value {
    let out = invoke(source, &suite.to_string());
    assert_eq!(out.status.code(), Some(i32::from(failed != 0)), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let data: Value = serde_json::from_slice(&out.stdout).expect("JSON report");
    let count = suite["cases"].as_array().unwrap().len();
    assert_eq!(data["failed"], failed, "{data}");
    assert_eq!(data["passed"], count - failed);
    assert_eq!(data["cases"].as_array().unwrap().len(), count);
    for i in 0..count {
        let row = &data["cases"][i];
        assert_eq!(row["name"], suite["cases"][i]["name"]);
        assert_eq!(row["passed"], row.get("diff").is_none());
    }
    data
}

#[test]
fn orders_check_the_threshold_and_recover_after_failure() {
    report(RULES, &orders(), 0);
}
