//! Header grammar. Each condition column owns a distinct fact binding.
use rules::Mode;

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

pub fn parse(header: &[String]) -> Result<Vec<Column<'_>>, Error> {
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
    Ok(columns)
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
