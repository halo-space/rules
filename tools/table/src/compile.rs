//! Compile once, then publish either the validated JSON or its source map.
#[cfg(test)]
mod tests;

use rules::{Compiler, Limits, limits::Compile};
use serde::Serialize;
use serde_json::Value;

use crate::{Error, column, csv::Reader, map::Map, row};

pub struct Output<'a> {
    pub rules: Vec<u8>,
    pub map: Map<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Definition<'a> {
    schema_version: &'static str,
    id: &'a str,
    policy: &'a str,
    rules: Vec<Value>,
}

pub fn table<'a>(
    id: &'a str,
    policy: &'a str,
    text: &str,
    limits: Compile,
) -> Result<Output<'a>, Error> {
    let mut input = Reader::new(text);
    let header = input
        .next()?
        .ok_or_else(|| Error::new("missing header").row(1))?;
    let compiler = Compiler::with_limits(Limits {
        compile: limits,
        ..Limits::default()
    });
    let columns = column::parse(&header, &compiler)?;
    let mut definition = Definition {
        schema_version: "1.0",
        id,
        policy,
        rules: Vec::new(),
    };
    let mut rows = Vec::new();
    let max = limits.max_rule_bytes;
    let mut remaining = max - rules::json::encode(&definition, max)?.len();
    while let Some(cells) = input.next()? {
        let index = rows.len();
        if index == limits.max_rules {
            return Err(Error::new("too many rule rows").row(index + 2));
        }
        let (rule, source) = row::build(&columns, &cells, index, max)?;
        // Charge repeated header text as it expands, before retaining another rule.
        remaining = remaining.saturating_sub(usize::from(index != 0));
        let size = rules::json::encode(&rule, remaining)
            .map_err(|error| Error::from(error).row(source.row))?
            .len();
        remaining -= size;
        definition.rules.push(rule);
        rows.push(source);
    }
    if rows.is_empty() {
        return Err(Error::new("expected at least one data row").row(2));
    }
    let map = Map {
        id,
        policy,
        columns: header,
        rules: rows,
    };
    let rules = rules::json::encode(&definition, max)?;
    drop(definition);
    let source = std::str::from_utf8(&rules).map_err(|e| Error::new(e.to_string()))?;
    compiler
        .validate(source)
        .map_err(|cause| map.diagnostic(&cause))?;
    Ok(Output { rules, map })
}
