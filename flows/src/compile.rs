use serde_json::Value;

use crate::Error;
use crate::definition::Definition;
use crate::error::Code;
use crate::limits::check;
use crate::plan::{Node, Plan};
use crate::{Limits, Registry};
use rules::json::Source;

mod graph;
mod joins;
mod routes;

pub(crate) fn from_source(
    input: Source,
    registry: &Registry,
    limits: Limits,
) -> Result<Plan, Error> {
    let max = limits.compile.max_definition_bytes;
    if let Source::Text(text) = &input {
        check("definition bytes", max, text.len())?;
    }
    let value = rules::json::decode(input, max).map_err(|error| invalid_json(&error))?;
    compile(value, registry, limits)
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
    Error::new(code, format!("invalid flow JSON: {message}"))
}

fn invalid_schema(error: &serde_json::Error) -> Error {
    Error::new(Code::InvalidJson, format!("invalid flow JSON: {error}"))
}

fn compile(value: Value, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    let definition: Definition =
        serde_json::from_value(value).map_err(|error| invalid_schema(&error))?;
    let graph = graph::validate(&definition, limits.compile)?;
    let mut nodes = Vec::with_capacity(definition.nodes.len());
    for (node, edges) in definition.nodes.into_iter().zip(graph.edges) {
        let factory = registry.get(&node.kind).ok_or_else(|| {
            Error::new(
                Code::UnknownComponent,
                format!("component kind '{}' is not registered", node.kind),
            )
            .at_node(&node.id)
        })?;
        let component = factory
            .build(&node.config)
            .map_err(|error| error.at_node(&node.id))?;
        let routes = routes::index(
            component.routes(),
            edges,
            &node.unhandled,
            definition.strict,
        )
        .map_err(|error| error.at_node(&node.id))?;
        nodes.push(Node {
            id: node.id.into(),
            component,
            routes,
        });
    }
    Ok(Plan {
        id: definition.id,
        entry: graph.entry,
        joins: graph.joins,
        nodes,
        limits: limits.run,
    })
}
