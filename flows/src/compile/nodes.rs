use std::collections::HashMap;

use serde_json::Value;

use super::{graph::Edge, routes};
use crate::registry::Registration;
use crate::{Error, Registry, Route, definition, error::Code, plan};

pub(super) fn build(
    nodes: Vec<definition::Node>,
    source: &Value,
    edges: Vec<Vec<Edge>>,
    strict: bool,
    registry: &Registry,
) -> Result<Vec<plan::Node>, Error> {
    let entries = resolve(&nodes, registry)?;
    let mut compiled = Vec::with_capacity(nodes.len());
    for (index, (node, edges)) in nodes.into_iter().zip(edges).enumerate() {
        let component = entries[index]
            .build(&source[index]["config"])
            .map_err(|error| config_error(index, &node.id, error))?;
        let routes = index_routes(index, &node, component.routes(), edges, strict)?;
        compiled.push(plan::Node {
            id: node.id.into(),
            component,
            routes,
        });
    }
    Ok(compiled)
}

pub(super) fn resolve<'a>(
    nodes: &[definition::Node],
    registry: &'a Registry,
) -> Result<Vec<&'a Registration>, Error> {
    let mut entries = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.iter().enumerate() {
        let entry = registry.get(&node.kind).ok_or_else(|| {
            Error::new(
                Code::UnknownComponent,
                format!("component kind '{}' is not registered", node.kind),
            )
            .at(format!("nodes[{index}].kind"))
            .at_node(&node.id)
        })?;
        entries.push(entry);
    }
    Ok(entries)
}

pub(super) fn config_error(index: usize, id: &str, error: Error) -> Error {
    error.under(format!("nodes[{index}].config")).at_node(id)
}

pub(super) fn index_routes(
    index: usize,
    node: &definition::Node,
    declared: &[Route],
    edges: Vec<Edge>,
    strict: bool,
) -> Result<HashMap<Route, plan::Targets>, Error> {
    routes::index(index, declared, edges, &node.unhandled, strict)
        .map_err(|error| error.at_node(&node.id))
}
