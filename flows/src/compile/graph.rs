use std::collections::{HashMap, HashSet, VecDeque};

use crate::Error;
use crate::definition::Definition;
use crate::error::{Code, invalid};
use crate::limits::check;
use crate::{Route, limits::Compile};

pub(super) struct Graph {
    pub entry: usize,
    pub edges: Vec<Vec<Edge>>,
    pub joins: HashMap<usize, crate::plan::Slots>,
}

pub(super) struct Edge {
    pub index: usize,
    pub target: usize,
    pub route: Route,
}

pub(super) fn validate(definition: &Definition, limits: Compile) -> Result<Graph, Error> {
    validate_name("flow id", &definition.id).map_err(|error| error.at("id"))?;
    validate_name("entry", &definition.entry).map_err(|error| error.at("entry"))?;
    if definition.nodes.is_empty() {
        return Err(invalid("flow must contain at least one node").at("nodes"));
    }
    check("nodes", limits.max_nodes, definition.nodes.len())
        .map_err(|error| error.at(format!("nodes[{}]", limits.max_nodes)))?;
    check("edges", limits.max_edges, definition.edges.len())
        .map_err(|error| error.at(format!("edges[{}]", limits.max_edges)))?;

    let mut indexes = HashMap::with_capacity(definition.nodes.len());
    for (index, node) in definition.nodes.iter().enumerate() {
        validate_name("node id", &node.id)
            .map_err(|error| error.at(format!("nodes[{index}].id")))?;
        validate_name("component kind", &node.kind)
            .map_err(|error| error.at(format!("nodes[{index}].kind")).at_node(&node.id))?;
        if indexes.insert(node.id.as_str(), index).is_some() {
            return Err(Error::new(
                Code::DuplicateNode,
                format!("node '{}' is defined more than once", node.id),
            )
            .at(format!("nodes[{index}].id")));
        }
    }

    let entry = indexes
        .get(definition.entry.as_str())
        .copied()
        .ok_or_else(|| {
            invalid(format!("entry node '{}' does not exist", definition.entry)).at("entry")
        })?;
    let (edges, incoming) = build_edges(definition, &indexes)?;
    validate_reachability(definition, entry, &edges)?;
    validate_acyclic(incoming, &edges)?;

    let joins = super::joins::compile(definition, &indexes, &edges)?;
    super::exits::check(&definition.nodes, &edges)?;
    Ok(Graph {
        entry,
        edges,
        joins,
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

    let mut seen = HashSet::with_capacity(definition.edges.len());
    for (index, edge) in definition.edges.iter().enumerate() {
        let at = |field: &str| format!("edges[{index}].{field}");
        let source = indexes.get(edge.from.as_str()).copied().ok_or_else(|| {
            invalid(format!("edge source '{}' does not exist", edge.from)).at(at("from"))
        })?;
        let target = indexes.get(edge.to.as_str()).copied().ok_or_else(|| {
            invalid(format!("edge target '{}' does not exist", edge.to)).at(at("to"))
        })?;
        if source == target {
            return Err(
                invalid(format!("node '{}' cannot have a self-edge", edge.from)).at(at("to")),
            );
        }
        if !seen.insert((source, edge.route.as_str(), target)) {
            return Err(invalid(format!(
                "duplicate edge from '{}' via '{}' to '{}'",
                edge.from, edge.route, edge.to
            ))
            .at(format!("edges[{index}]"))
            .at_node(&edge.from));
        }
        incoming[target] = incoming[target]
            .checked_add(1)
            .ok_or_else(|| invalid("incoming edge count overflow").at(at("to")))?;
        edges[source].push(Edge {
            index,
            target,
            route: Route::new(edge.route.clone()).map_err(|error| error.at(at("route")))?,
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
            Code::UnreachableNode,
            format!(
                "node '{}' is not reachable from entry '{}'",
                definition.nodes[index].id, definition.entry
            ),
        )
        .at(format!("nodes[{index}]")));
    }
    Ok(())
}

fn validate_acyclic(mut incoming: Vec<usize>, edges: &[Vec<Edge>]) -> Result<(), Error> {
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
        return Err(Error::new(Code::Cycle, "flow graph must be acyclic").at("edges"));
    }
    Ok(())
}

fn validate_name(label: &str, value: &str) -> Result<(), Error> {
    if value.is_empty() || value.trim() != value {
        return Err(invalid(format!("{label} must be non-empty and trimmed")));
    }
    Ok(())
}
