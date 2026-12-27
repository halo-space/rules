use rules::json::Source;
use serde_json::Value;

use crate::definition::schema;
use crate::error::Code;
use crate::limits::check;
use crate::plan::Plan;
use crate::{Error, Limits, Registry};

mod exits;
mod graph;
mod joins;
mod nodes;
mod routes;

pub(crate) fn from_source(
    input: Source<'_>,
    registry: &Registry,
    limits: Limits,
) -> Result<Plan, Error> {
    let max = limits.compile.max_definition_bytes;
    if let Source::Text(text) = &input {
        check("definition bytes", max, text.len()).map_err(|error| error.at("$"))?;
    }
    let value = rules::json::decode(input, max).map_err(|error| invalid_json(&error))?;
    compile(&value, registry, limits)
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

fn compile(value: &Value, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    let definition = schema::read(value)?;
    let graph = graph::validate(&definition, limits.compile)?;
    let nodes = nodes::build(
        definition.nodes,
        &value["nodes"],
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
