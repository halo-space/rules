use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::definition::Node;
use crate::plan::{Labels, Routes, Targets};
use crate::registry::Registration;
use crate::{Error, Route, error::Code};

use super::{exits, graph::Edge};

#[cfg(test)]
mod tests;

/// Lives for one build or preview, so a kind always names the same handler.
pub(super) struct Index {
    fixed: Option<HashMap<String, Labels>>,
    strict: bool,
}

impl Index {
    pub(super) fn new(strict: bool, nodes: usize) -> Self {
        Self {
            fixed: (nodes > 1).then(HashMap::new),
            strict,
        }
    }

    pub(super) fn node(
        &mut self,
        index: usize,
        node: &Node,
        entry: &Registration,
        declared: &[Route],
        edges: Vec<Edge>,
    ) -> Result<Routes, Error> {
        let at = |error: Error| error.at_node(&node.id);
        let routes = if let Some(fixed) = &mut self.fixed
            && matches!(entry, Registration::Bound(_))
            && !declared.is_empty()
        {
            let labels = labels(fixed, index, &node.kind, declared).map_err(at)?;
            shared(labels, edges)
        } else {
            local(index, declared, edges)
        }
        .map_err(at)?;
        if self.strict || !node.unhandled.is_empty() {
            exits::coverage(index, declared, &routes, &node.unhandled, self.strict).map_err(at)?;
        }
        Ok(routes)
    }
}

fn labels(
    fixed: &mut HashMap<String, Labels>,
    index: usize,
    kind: &str,
    declared: &[Route],
) -> Result<Labels, Error> {
    if let Some(labels) = fixed.get(kind) {
        return Ok(Arc::clone(labels));
    }
    let mut labels = HashSet::with_capacity(declared.len());
    for route in declared {
        if !labels.insert(route.clone()) {
            return Err(duplicate(index, route));
        }
    }
    let labels = Arc::new(labels);
    fixed.insert(kind.to_owned(), Arc::clone(&labels));
    Ok(labels)
}

fn shared(labels: Labels, mut edges: Vec<Edge>) -> Result<Routes, Error> {
    for edge in &edges {
        if !labels.contains(&edge.route) {
            return Err(unsupported(edge));
        }
    }
    if edges.len() == 1
        && let Some(edge) = edges.pop()
    {
        return Ok(Routes::Direct(labels, edge.route, edge.target));
    }
    let mut targets = HashMap::new();
    for edge in edges {
        targets
            .entry(edge.route)
            .or_insert(Targets::Exit)
            .push(edge.target);
    }
    Ok(Routes::Shared(labels, targets))
}

fn local(index: usize, declared: &[Route], edges: Vec<Edge>) -> Result<Routes, Error> {
    let mut routes = HashMap::with_capacity(declared.len());
    for route in declared {
        if routes.insert(route.clone(), Targets::Exit).is_some() {
            return Err(duplicate(index, route));
        }
    }
    for edge in edges {
        routes
            .get_mut(&edge.route)
            .ok_or_else(|| unsupported(&edge))?
            .push(edge.target);
    }
    Ok(Routes::Local(routes))
}

fn duplicate(node: usize, route: &Route) -> Error {
    Error::new(
        Code::InvalidConfiguration,
        format!("component declares duplicate route '{route}'"),
    )
    .at(format!("nodes[{node}].config"))
}

fn unsupported(edge: &Edge) -> Error {
    Error::new(
        Code::UnsupportedRoute,
        format!("route '{}' is not declared by its component", edge.route),
    )
    .at(format!("edges[{}].route", edge.index))
}
