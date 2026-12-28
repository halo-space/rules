//! Translate one row without changing the order of bindings or actions.
use serde_json::{Value, json};

use crate::{
    Error,
    column::Column,
    map::{Cell, Rule},
};

pub fn build(
    columns: &[Column<'_>],
    cells: &[String],
    index: usize,
    limit: usize,
) -> Result<(Value, Rule), Error> {
    let row = index + 2;
    if cells.len() != columns.len() {
        return Err(Error::new(format!(
            "expected {} cells, found {}",
            columns.len(),
            cells.len()
        ))
        .at(row, cells.len().min(columns.len()) + 1));
    }
    let mut rule = json!({});
    let mut vars = Vec::new();
    let mut when = Vec::new();
    let mut then = Vec::new();
    let mut source = Rule {
        row,
        id: String::new(),
        cells: Vec::new(),
    };
    for (offset, (&column, text)) in columns.iter().zip(cells).enumerate() {
        let number = offset + 1;
        let value = text.trim();
        let issue = |message, field: &str| {
            Error::new(message)
                .at(row, number)
                .path(format!("rules[{index}].{field}"))
        };
        let path = match column {
            Column::Id => {
                rule["id"] = json!(text);
                source.id.clone_from(text);
                format!("rules[{index}].id")
            }
            Column::Rank | Column::Enabled | Column::Action(_) if value.is_empty() => continue,
            Column::Rank => {
                rule["rank"] = json!(
                    value
                        .parse::<i32>()
                        .map_err(|_| issue("expected a signed 32-bit rank", "rank"))?
                );
                format!("rules[{index}].rank")
            }
            Column::Enabled => {
                rule["enabled"] = json!(
                    value
                        .parse::<bool>()
                        .map_err(|_| issue("expected true or false", "enabled"))?
                );
                format!("rules[{index}].enabled")
            }
            Column::Var(name) => {
                vars.push(json!({"name": name, "expression": text}));
                format!("rules[{index}].vars[{}]", vars.len() - 1)
            }
            Column::When(pattern) => {
                let target = when.len();
                let item = pattern
                    .build(text)
                    .map_err(|message| issue(message, &format!("when[{target}].where")))?;
                when.push(item);
                format!("rules[{index}].when[{target}]")
            }
            Column::Action(action) => {
                let path = format!("rules[{index}].then[{}]", then.len());
                let Some(value) = action
                    .build(text, limit, &path)
                    .map_err(|error| error.at(row, number))?
                else {
                    continue;
                };
                then.push(value);
                path
            }
        };
        source.cells.push(Cell {
            column: number,
            path,
        });
    }
    if !vars.is_empty() {
        rule["vars"] = Value::Array(vars);
    }
    rule["when"] = Value::Array(when);
    rule["then"] = Value::Array(then);
    Ok((rule, source))
}
