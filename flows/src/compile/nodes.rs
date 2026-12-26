use serde_json::Value;

use super::{graph::Edge, routes};
use crate::{Error, Factory, Registry, definition, error::Code, plan};

pub(super) fn build(
    nodes: Vec<definition::Node>,
    source: &Value,
    edges: Vec<Vec<Edge>>,
    strict: bool,
    registry: &Registry,
) -> Result<Vec<plan::Node>, Error> {
    let factories = resolve(&nodes, registry)?;
    let mut compiled = Vec::with_capacity(nodes.len());
    for (index, (node, edges)) in nodes.into_iter().zip(edges).enumerate() {
        let component = factories[index]
            .build(&source[index]["config"])
            .map_err(|error| {
                error
                    .under(format!("nodes[{index}].config"))
                    .at_node(&node.id)
            })?;
        let routes = routes::index(index, component.routes(), edges, &node.unhandled, strict)
            .map_err(|error| error.at_node(&node.id))?;
        compiled.push(plan::Node {
            id: node.id.into(),
            component,
            routes,
        });
    }
    Ok(compiled)
}

fn resolve<'a>(
    nodes: &[definition::Node],
    registry: &'a Registry,
) -> Result<Vec<&'a dyn Factory>, Error> {
    let mut factories = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.iter().enumerate() {
        let factory = registry.get(&node.kind).ok_or_else(|| {
            Error::new(
                Code::UnknownComponent,
                format!("component kind '{}' is not registered", node.kind),
            )
            .at(format!("nodes[{index}].kind"))
            .at_node(&node.id)
        })?;
        factories.push(factory);
    }
    Ok(factories)
}
