use super::{Mode, Output, Value, invoke, json, launch};

fn plan(id: &str, value: &Value) -> String {
    json!({"schemaVersion":"1.0","id":"orders","rules":[{
        "id":id, "when":[{"type":"order","as":"o","where":"o.active == true"}],
        "then":[{"type":"event","event":"pay","payload":value}]
    }]})
    .to_string()
}

fn case(index: usize, active: &Value) -> Value {
    json!({"name":format!("c{index}"),
        "facts":[{"type":"order","id":"A","data":{"active":active}}],
        "expect":{"events":[]}
    })
}

fn overflow(out: &Output, index: usize, counts: &str) {
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout.len(), 0);
    let text = std::str::from_utf8(&out.stderr).unwrap();
    assert!(
        text.contains(&format!(
            "exceeds 33554432 bytes at cases[{index}] (\"c{index}\")"
        )),
        "{text}"
    );
    assert!(text.contains(counts), "{text}");
    assert!(text.len() < 400);
}

#[test]
fn spilled_rows_keep_escaped_paths_and_the_last_failure() {
    let key = "payment\"\n".repeat(4096);
    let id = "r".repeat(65536);
    let old = plan(&id, &json!({&key: 1}));
    let new = plan(&id, &json!({&key: 2}));
    let rows = (0..18).map(|i| case(i, &json!(true))).collect::<Vec<_>>();
    let suite = json!({"cases":rows}).to_string();
    let check = invoke(&old, &suite);
    assert_eq!(check.status.code(), Some(1));
    assert_eq!(check.stderr.len(), 0);
    let report: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(report["failed"], 18);
    assert_eq!(report["cases"][17]["diff"]["ruleId"], id);

    let replay = launch(&old, Mode::Compare(&new), &suite);
    assert_eq!(replay.status.code(), Some(1));
    assert_eq!(replay.stderr.len(), 0);
    let report: Value = serde_json::from_slice(&replay.stdout).unwrap();
    assert_eq!(report["changed"], 18);
    let path = format!("actions[0].payload[{}]", json!(key));
    for (i, row) in report["cases"].as_array().unwrap().iter().enumerate() {
        assert_eq!(row["name"], format!("c{i}"));
        assert_eq!(row["diffs"][0]["path"], path);
        assert_eq!(row["diffs"][0]["ruleId"], id);
        assert_eq!(row["truncated"], false);
    }
}

#[test]
fn assertion_overflow_counts_failures_after_the_crossing_case() {
    let rule = plan(&"r".repeat(1024 * 1024), &json!({}));
    let cases = (0..34)
        .map(|i| case(i, &json!(i != 32)))
        .collect::<Vec<_>>();
    let out = invoke(&rule, &json!({"cases":cases}).to_string());
    overflow(&out, 31, "failed=33, total=34");
}

#[test]
fn identical_error_summaries_cannot_hide_a_late_change_or_report_success() {
    let id = "r".repeat(1024 * 1024);
    let old = plan(&id, &json!({"value":1}));
    let new = plan(&id, &json!({"value":2}));
    let mut cases = (0..16)
        .map(|i| case(i, &json!("invalid")))
        .collect::<Vec<_>>();
    let out = launch(
        &old,
        Mode::Compare(&new),
        &json!({"cases":cases}).to_string(),
    );
    overflow(&out, 15, "changed=0, total=16");

    cases.push(case(16, &json!(true)));
    let out = launch(
        &old,
        Mode::Compare(&new),
        &json!({"cases":cases}).to_string(),
    );
    overflow(&out, 15, "changed=1, total=17");
}

#[cfg(unix)]
#[test]
fn a_bad_temp_directory_only_affects_reports_that_spill() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let rule = dir.path().join("rules.json");
    let cases = dir.path().join("cases.json");
    std::fs::write(&rule, plan(&"r".repeat(1024 * 1024), &json!({})))?;
    let run = |active| {
        let suite = json!({"cases":[case(0, &json!(active))]});
        std::fs::write(&cases, suite.to_string())?;
        std::process::Command::new(env!("CARGO_BIN_EXE_halo-cases"))
            .env("TMPDIR", &rule)
            .arg(&rule)
            .arg(&cases)
            .output()
    };
    assert!(run(false)?.status.success());
    let out = run(true)?;
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout.len(), 0);
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.starts_with("report cases[0] (\"c0\"): "), "{text}");
    assert!(!text.contains("exceeds"));
    Ok(())
}
