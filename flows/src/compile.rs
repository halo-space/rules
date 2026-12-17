use crate::definition::Definition;
use crate::error::{Error, ErrorCode};
use crate::limits::check;
use crate::plan::{Node, Plan};
use crate::{Limits, Registry};

mod graph;
mod joins;
mod routes;

pub(crate) fn from_json(input: &str, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    check("definition bytes", limits.max_definition_bytes, input.len())?;
    let definition: Definition = rules::json::parse(input)
        .and_then(serde_json::from_value)
        .map_err(|error| {
            Error::new(
                ErrorCode::InvalidJson,
                format!("invalid flow JSON: {error}"),
            )
        })?;
    compile(definition, registry, limits)
}

fn compile(definition: Definition, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    let graph = graph::validate(&definition, limits)?;
    let mut nodes = Vec::with_capacity(definition.nodes.len());
    for (node, edges) in definition.nodes.into_iter().zip(graph.edges) {
        let factory = registry.get(&node.kind).ok_or_else(|| {
            Error::new(
                ErrorCode::UnknownComponent,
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
