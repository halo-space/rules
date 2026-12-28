//! Header grammar. Each condition column owns a distinct fact binding.
use rules::{Compiler, Mode};

use crate::{Error, action::Action, pattern::Pattern};

#[derive(Clone, Copy)]
pub enum Column<'a> {
    Id,
    Rank,
    Enabled,
    Var(&'a str),
    When(Pattern<'a>),
    Action(Action<'a>),
}

pub fn parse<'a>(header: &'a [String], compiler: &Compiler) -> Result<Vec<Column<'a>>, Error> {
    let mut columns = Vec::with_capacity(header.len());
    let mut id = false;
    let mut rank = false;
    let mut enabled = false;
    let mut condition = false;
    for (index, name) in header.iter().enumerate() {
        let at = |message| Error::new(message).at(1, index + 1);
        let column = match name.as_str() {
            "id" => {
                unique(&mut id).map_err(at)?;
                Column::Id
            }
            "rank" => {
                unique(&mut rank).map_err(at)?;
                Column::Rank
            }
            "enabled" => {
                unique(&mut enabled).map_err(at)?;
                Column::Enabled
            }
            name => parse_named(name).map_err(at)?,
        };
        condition |= matches!(column, Column::When(_));
        columns.push(column);
    }
    if !id || !condition {
        return Err(Error::new("expected id and at least one fact column").row(1));
    }
    targets(&columns, compiler)?;
    Ok(columns)
}

// Assignments may precede the patterns they write to.
fn targets(columns: &[Column<'_>], compiler: &Compiler) -> Result<(), Error> {
    let bindings = columns.iter().filter_map(|column| match column {
        Column::When(pattern) => Some(pattern.binding()),
        _ => None,
    });
    for (index, column) in columns.iter().enumerate() {
        if let Column::Action(Action::Assign(target)) = column {
            compiler
                .validate_target(target, bindings.clone())
                .map_err(|error| Error::from(error).at(1, index + 1))?;
        }
    }
    Ok(())
}

fn unique(seen: &mut bool) -> Result<(), &'static str> {
    if std::mem::replace(seen, true) {
        return Err("duplicate metadata column");
    }
    Ok(())
}

fn parse_named(header: &str) -> Result<Column<'_>, &'static str> {
    let (role, name) = header.split_once(':').ok_or("unknown column")?;
    if name.is_empty() || name.trim() != name {
        return Err("expected a non-empty, trimmed column argument");
    }
    match role {
        "var" => Ok(Column::Var(name)),
        "assign" => Ok(Column::Action(Action::Assign(name))),
        "event" => Ok(Column::Action(Action::Event(name))),
        "invoke" => Ok(Column::Action(Action::Invoke(name))),
        "when" => Pattern::parse(name, Mode::One).map(Column::When),
        "exists" => Pattern::parse(name, Mode::Exists).map(Column::When),
        "not" => Pattern::parse(name, Mode::Not).map(Column::When),
        _ => Err("unknown column"),
    }
}
