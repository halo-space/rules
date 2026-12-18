use serde_json::Value;

use crate::definition::Definition;
use crate::error::{Code, Error};
use crate::limits::check;
use crate::plan::{Node, Plan};
use crate::{Limits, Registry};

mod graph;
mod joins;
mod routes;

pub(crate) fn from_json(input: &str, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    check("definition bytes", limits.max_definition_bytes, input.len())?;
    let value = rules::json::parse(input).map_err(|error| invalid_json(&error))?;
    compile(value, registry, limits)
}

pub(crate) fn from_value(value: Value, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    let value = rules::json::normalize(value, limits.max_definition_bytes).map_err(|error| {
        let code = match error.code() {
            rules::error::Code::ResourceLimitExceeded => Code::ResourceLimitExceeded,
            _ => Code::InvalidJson,
        };
        Error::new(code, error.to_string())
    })?;
    compile(value, registry, limits)
}

fn invalid_json(error: &serde_json::Error) -> Error {
    Error::new(Code::InvalidJson, format!("invalid flow JSON: {error}"))
}

fn compile(value: Value, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    let definition: Definition =
        serde_json::from_value(value).map_err(|error| invalid_json(&error))?;
    let graph = graph::validate(&definition, limits)?;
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
            id: node.id,
            component,
            routes,
        });
    }
    Ok(Plan {
        id: definition.id,
        entry: graph.entry,
        joins: graph.joins,
        nodes,
        limits,
    })
}
