//! Import a CSV decision table using only the public rule compiler.
mod action;
mod column;
mod compile;
mod csv;
mod error;
mod map;
mod pattern;
mod row;

use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use error::Error;
use rules::limits::Compile;

const USAGE: &str = "Usage: halo-table [map] <id> <policy> <table.csv>";

fn main() -> ExitCode {
    match cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut stderr = io::stderr().lock();
            let _ = serde_json::to_writer(&mut stderr, &error);
            let _ = writeln!(stderr);
            ExitCode::from(2)
        }
    }
}

fn cli() -> Result<(), Error> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if matches!(args.as_slice(), [arg] if arg == "-h" || arg == "--help") {
        println!(
            "{USAGE}\n\nEmit Rule JSON or its separate coordinate map. Policies: all, first, priority, unique."
        );
        return Ok(());
    }
    let (id, policy, path, map) = match args.as_slice() {
        [id, policy, path] => (id, policy, path, false),
        [mode, id, policy, path] if mode == "map" => (id, policy, path, true),
        _ => return Err(Error::new(USAGE)),
    };
    let limits = Compile::default();
    let id = id.to_str().ok_or_else(|| Error::new("expected UTF-8 id"))?;
    let policy = policy
        .to_str()
        .ok_or_else(|| Error::new("expected UTF-8 policy"))?;
    let input = read(Path::new(path), limits.max_rule_bytes)?;
    let result = compile::table(id, policy, &input, limits)?;
    let bytes = if map {
        serde_json::to_vec(&result.map).map_err(|e| Error::new(e.to_string()))?
    } else {
        result.rules
    };
    let mut out = io::stdout().lock();
    out.write_all(&bytes)
        .and_then(|()| out.flush())
        .map_err(|e| Error::new(e.to_string()))
}

fn read(path: &Path, limit: usize) -> Result<String, Error> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
    if bytes.len() > limit {
        return Err(Error::new(format!("input exceeds {limit} bytes")));
    }
    String::from_utf8(bytes).map_err(|e| Error::new(e.to_string()))
}
