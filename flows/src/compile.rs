use std::collections::{HashMap, HashSet, VecDeque};

use crate::definition::Definition;
use crate::error::{Error, ErrorCode, invalid};
use crate::limits::check;
use crate::plan::{Edge, Node, Plan};
use crate::{Limits, Registry, Route};

pub(crate) fn from_json(input: &str, registry: &Registry, limits: Limits) -> Result<Plan, Error> {
    check("definition bytes", limits.max_definition_bytes, input.len())?;
    let definition: Definition = crate::json::parse(input)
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
    validate_name("flow id", &definition.id)?;
    validate_name("entry", &definition.entry)?;
    if definition.nodes.is_empty() {
        return Err(invalid("flow must contain at least one node"));
    }
    check("nodes", limits.max_nodes, definition.nodes.len())?;
    check("edges", limits.max_edges, definition.edges.len())?;

    let mut indexes = HashMap::with_capacity(definition.nodes.len());
    for (index, node) in definition.nodes.iter().enumerate() {
        validate_name("node id", &node.id)?;
        validate_name("component kind", &node.kind)?;
        if indexes.insert(node.id.as_str(), index).is_some() {
            return Err(Error::new(
                ErrorCode::DuplicateNode,
                format!("node '{}' is defined more than once", node.id),
            ));
        }
    }

    let entry = indexes
        .get(definition.entry.as_str())
        .copied()
        .ok_or_else(|| invalid(format!("entry node '{}' does not exist", definition.entry)))?;
    let (edges, incoming) = build_edges(&definition, &indexes)?;
    validate_reachability(&definition, entry, &edges)?;
    validate_acyclic(&incoming, &edges)?;

    let mut nodes = Vec::with_capacity(definition.nodes.len());
    for node in &definition.nodes {
        let factory = registry.get(&node.kind).ok_or_else(|| {
            Error::new(
                ErrorCode::UnknownComponent,
                format!(
                    "node '{}': component kind '{}' is not registered",
                    node.id, node.kind
                ),
            )
        })?;
        let component = factory
            .build(&node.config)
            .map_err(|error| error.at_node(&node.id))?;
        let routes: HashSet<_> = component.routes().iter().cloned().collect();
        if routes.len() != component.routes().len() {
            return Err(Error::new(
                ErrorCode::InvalidConfiguration,
                format!("node '{}': component declares a duplicate route", node.id),
            ));
        }
        nodes.push(Node {
            id: node.id.clone(),
            component,
            routes,
        });
    }

    for (source, outgoing) in edges.iter().enumerate() {
        for edge in outgoing {
            if !nodes[source].routes.contains(&edge.route) {
                return Err(Error::new(
                    ErrorCode::UnsupportedRoute,
                    format!(
                        "node '{}': route '{}' is not declared by its component",
                        nodes[source].id, edge.route
                    ),
                ));
            }
        }
    }

    Ok(Plan {
        id: definition.id,
        entry,
        nodes,
        edges,
        limits,
    })
}

fn build_edges(
    definition: &Definition,
    indexes: &HashMap<&str, usize>,
) -> Result<(Vec<Vec<Edge>>, Vec<usize>), Error> {
    let mut edges = (0..definition.nodes.len())
        .map(|_| Vec::new())
        .collect::<Vec<_>>();
    let mut incoming = vec![0_usize; definition.nodes.len()];

    for edge in &definition.edges {
        let source = indexes
            .get(edge.from.as_str())
            .copied()
            .ok_or_else(|| invalid(format!("edge source '{}' does not exist", edge.from)))?;
        let target = indexes
            .get(edge.to.as_str())
            .copied()
            .ok_or_else(|| invalid(format!("edge target '{}' does not exist", edge.to)))?;
        if source == target {
            return Err(invalid(format!(
                "node '{}' cannot have a self-edge",
                edge.from
            )));
        }
        incoming[target] = incoming[target]
            .checked_add(1)
            .ok_or_else(|| invalid("incoming edge count overflow"))?;
        edges[source].push(Edge {
            target,
            route: Route::new(edge.route.clone())?,
        });
    }
    Ok((edges, incoming))
}

fn validate_reachability(
    definition: &Definition,
    entry: usize,
    edges: &[Vec<Edge>],
) -> Result<(), Error> {
    let mut reached = vec![false; edges.len()];
    let mut pending = vec![entry];
    while let Some(source) = pending.pop() {
        if reached[source] {
            continue;
        }
        reached[source] = true;
        pending.extend(edges[source].iter().map(|edge| edge.target));
    }
    if let Some(index) = reached.iter().position(|reached| !reached) {
        return Err(Error::new(
            ErrorCode::UnreachableNode,
            format!(
                "node '{}' is not reachable from entry '{}'",
                definition.nodes[index].id, definition.entry
            ),
        ));
    }
    Ok(())
}

fn validate_acyclic(incoming: &[usize], edges: &[Vec<Edge>]) -> Result<(), Error> {
    let mut incoming = incoming.to_vec();
    let mut ready = incoming
        .iter()
        .enumerate()
        .filter_map(|(index, count)| (*count == 0).then_some(index))
        .collect::<VecDeque<_>>();
    let mut visited = 0_usize;
    while let Some(source) = ready.pop_front() {
        visited += 1;
        for edge in &edges[source] {
            incoming[edge.target] -= 1;
            if incoming[edge.target] == 0 {
                ready.push_back(edge.target);
            }
        }
    }
    if visited != edges.len() {
        return Err(Error::new(ErrorCode::Cycle, "flow graph must be acyclic"));
    }
    Ok(())
}

fn validate_name(label: &str, value: &str) -> Result<(), Error> {
    if value.is_empty() || value.trim() != value {
        return Err(invalid(format!("{label} must be non-empty and trimmed")));
    }
    Ok(())
}
