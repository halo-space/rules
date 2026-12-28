//! Source positions are separate from the executable definition.
use serde::Serialize;

use crate::Error;

#[derive(Serialize)]
pub struct Map<'a> {
    pub id: &'a str,
    pub policy: &'a str,
    pub columns: Vec<String>,
    pub rules: Vec<Rule>,
}

#[derive(Serialize)]
pub struct Rule {
    pub row: usize,
    pub id: String,
    pub cells: Vec<Cell>,
}

#[derive(Serialize)]
pub struct Cell {
    pub column: usize,
    pub path: String,
}

impl Map<'_> {
    pub fn diagnostic(&self, cause: &rules::Error) -> Error {
        let error = Error::from(cause);
        let Some(path) = cause.path() else {
            return error;
        };
        let Some(rule) = self.rule(path) else {
            return error;
        };
        for cell in &rule.cells {
            if path
                .strip_prefix(&cell.path)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
            {
                return error.at(rule.row, cell.column);
            }
        }
        error.row(rule.row)
    }

    fn rule(&self, path: &str) -> Option<&Rule> {
        let (index, _) = path.strip_prefix("rules[")?.split_once(']')?;
        self.rules.get(index.parse::<usize>().ok()?)
    }
}
