use rules::json::Source;
use serde_json::Value;

use super::{Prepared, graph, nodes, prepare};
use crate::definition;
use crate::inspect::{Check, Edge, Graph, Node};
use crate::registry::Registration;
use crate::{Error, Registry, limits::Compile, plan::Targets};

pub(crate) fn preview<'r>(
    input: Source<'_>,
    registry: Option<&'r Registry>,
    limits: Compile,
) -> Result<Graph<'r>, Error> {
    let Prepared {
        source,
        definition,
        graph,
    } = prepare(input, limits)?;
    let entries = registry
        .map(|registry| nodes::resolve(&definition.nodes, registry))
        .transpose()?;
    let mut nodes = Vec::with_capacity(definition.nodes.len());
    for (index, (node, edges)) in definition.nodes.into_iter().zip(graph.edges).enumerate() {
        let check = match &entries {
            None => Check::Unchecked,
            Some(entries) => check(
                entries[index],
                &source["nodes"][index]["config"],
                index,
                &node,
                edges,
                definition.strict,
            )?,
        };
        nodes.push(Node {
            id: node.id,
            kind: node.kind,
            join: node.join.unwrap_or_default(),
            unhandled: node.unhandled,
            check,
        });
    }
    Ok(Graph {
        id: definition.id,
        entry: definition.entry,
        strict: definition.strict,
        nodes,
        edges: definition
            .edges
            .into_iter()
            .map(|edge| Edge {
                from: edge.from,
                route: edge.route,
                to: edge.to,
            })
            .collect(),
    })
}

fn check<'r>(
    entry: &'r Registration,
    config: &Value,
    index: usize,
    node: &definition::Node,
    edges: Vec<graph::Edge>,
    strict: bool,
) -> Result<Check<'r>, Error> {
    let Some(routes) = entry
        .routes(config)
        .map_err(|error| nodes::config_error(index, &node.id, error))?
    else {
        return Ok(Check::Deferred);
    };
    let targets = nodes::index_routes(index, node, routes, edges, strict)?;
    let exits = routes
        .iter()
        .filter(|route| matches!(targets[*route], Targets::Exit))
        .collect();
    Ok(Check::Checked { routes, exits })
}
