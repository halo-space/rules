use std::collections::{HashMap, HashSet};

use crate::error::invalid;
use crate::plan::Targets;
use crate::{Error, Route, error::Code};

use super::graph::Edge;

pub(super) fn index(
    node: usize,
    declared: &[Route],
    edges: Vec<Edge>,
    unhandled: &[String],
    strict: bool,
) -> Result<HashMap<Route, Targets>, Error> {
    let mut routes = HashMap::with_capacity(declared.len());
    for route in declared {
        if routes.insert(route.clone(), Targets::Exit).is_some() {
            return Err(Error::new(
                Code::InvalidConfiguration,
                format!("component declares duplicate route '{route}'"),
            )
            .at(format!("nodes[{node}].config")));
        }
    }
    for edge in edges {
        let targets = routes.get_mut(&edge.route).ok_or_else(|| {
            Error::new(
                Code::UnsupportedRoute,
                format!("route '{}' is not declared by its component", edge.route),
            )
            .at(format!("edges[{}].route", edge.index))
        })?;
        targets.push(edge.target);
    }

    if strict || !unhandled.is_empty() {
        coverage(node, declared, &routes, unhandled, strict)?;
    }
    Ok(routes)
}

fn coverage(
    node: usize,
    declared: &[Route],
    routes: &HashMap<Route, Targets>,
    unhandled: &[String],
    strict: bool,
) -> Result<(), Error> {
    let mut unknown: HashSet<_> = unhandled.iter().map(String::as_str).collect();
    let mut missing = None;
    for route in declared {
        let listed = unknown.remove(route.as_str());
        if strict && !listed && missing.is_none() && matches!(routes[route], Targets::Exit) {
            missing = Some(route);
        }
    }

    // Explicit errors precede missing coverage. Diagnose in source order.
    if !unknown.is_empty()
        && let Some((index, label)) = unhandled
            .iter()
            .enumerate()
            .find(|(_, label)| unknown.contains(label.as_str()))
    {
        return Err(invalid(format!("unknown unhandled route '{label}'"))
            .at(format!("nodes[{node}].unhandled[{index}]")));
    }
    if let Some(route) = missing {
        return Err(invalid(format!(
            "route '{route}' needs a target or an explicit unhandled exit"
        ))
        .at(format!("nodes[{node}].unhandled")));
    }
    Ok(())
}
