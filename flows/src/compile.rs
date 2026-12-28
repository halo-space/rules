use rules::json::Source;
use serde_json::Value;

use crate::definition::{Definition, schema};
use crate::error::Code;
use crate::limits::{Compile, check};
use crate::plan::Plan;
use crate::{Error, Limits, Registry};

mod exits;
mod graph;
mod joins;
mod nodes;
mod preview;
mod routes;

pub(crate) use preview::preview;

struct Prepared {
    source: Value,
    definition: Definition,
    graph: graph::Graph,
}

pub(crate) fn from_source(
    input: Source<'_>,
    registry: &Registry,
    limits: Limits,
) -> Result<Plan, Error> {
    let Prepared {
        source,
        definition,
        graph,
    } = prepare(input, limits.compile)?;
    let nodes = nodes::build(
        definition.nodes,
        &source["nodes"],
        graph.edges,
        definition.strict,
        registry,
    )?;
    Ok(Plan {
        id: definition.id,
        entry: graph.entry,
        joins: graph.joins,
        nodes,
        limits: limits.run,
    })
}

fn prepare(input: Source<'_>, limits: Compile) -> Result<Prepared, Error> {
    let max = limits.max_definition_bytes;
    if let Source::Text(text) = &input {
        check("definition bytes", max, text.len()).map_err(|error| error.at("$"))?;
    }
    let value = rules::json::decode(input, max).map_err(|error| invalid_json(&error))?;
    let definition = schema::read(&value)?;
    let graph = graph::validate(&definition, limits)?;
    Ok(Prepared {
        source: value,
        definition,
        graph,
    })
}

fn invalid_json(error: &rules::Error) -> Error {
    let code = match error.code() {
        rules::error::Code::ResourceLimitExceeded => Code::ResourceLimitExceeded,
        _ => Code::InvalidJson,
    };
    let message = if code == Code::ResourceLimitExceeded {
        error.message().replace("JSON bytes", "definition bytes")
    } else {
        error.to_string()
    };
    Error::new(code, format!("invalid flow JSON: {message}")).at(error.path().unwrap_or("$"))
}
