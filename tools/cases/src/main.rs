//! Check local rule cases using only the public engine API.
mod compare;
mod coverage;
mod diagnostic;
mod diff;
mod run;
mod suite;

use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use rules::Limits;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "Usage: halo-cases <rules.json> <cases.json>
       halo-cases compare <old.json> <new.json> <cases.json>
       halo-cases coverage <rules.json> <cases.json>";

fn main() -> ExitCode {
    match cli() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn cli() -> Result<bool> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if matches!(args.as_slice(), [arg] if arg == "--help" || arg == "-h") {
        println!(
            "{USAGE}\n\nCheck expectations, compare two versions, or measure rule coverage.\n\
                  Read JSON files and write a JSON report to stdout. No commands are sent.\n\
                  Exit codes: 0 success, 1 failed assertions, differences or failed coverage runs, 2 setup or tool error."
        );
        return Ok(true);
    }
    let limits = Limits::default();
    let rules = |path: &std::ffi::OsString| read(Path::new(path), limits.compile.max_rule_bytes);
    let limit = limits.run.max_input_bytes;
    match args.as_slice() {
        [rules_path, cases] => {
            let source = rules(rules_path)?;
            let suite = suite::parse(&read(Path::new(cases), limit)?, limit)?;
            let report = run::check(&source, suite)?;
            write(&report)?;
            Ok(report.failed == 0)
        }
        [mode, path, cases] if mode == "coverage" => {
            let source = rules(path)?;
            let suite = suite::replay(&read(Path::new(cases), limit)?, limit)?;
            let report = coverage::run(&source, suite)?;
            write(&report)?;
            Ok(report.complete())
        }
        [mode, old, new, cases] if mode == "compare" => {
            let old = rules(old)?;
            let new = rules(new)?;
            let suite = suite::replay(&read(Path::new(cases), limit)?, limit)?;
            let report = compare::run(&old, &new, suite)?;
            write(&report)?;
            Ok(report.changed == 0)
        }
        _ => Err(USAGE.into()),
    }
}

fn write(report: &impl serde::Serialize) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, report)?;
    writeln!(out)?;
    out.flush()?;
    Ok(())
}

fn read(path: &Path, limit: usize) -> Result<String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if bytes.len() > limit {
        return Err(format!("{} exceeds {limit} bytes", path.display()).into());
    }
    String::from_utf8(bytes).map_err(|error| format!("{}: {error}", path.display()).into())
}
