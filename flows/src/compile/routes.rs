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

    let mut exits = HashSet::with_capacity(unhandled.len());
    for (index, label) in unhandled.iter().enumerate() {
        let at = |error: Error| error.at(format!("nodes[{node}].unhandled[{index}]"));
        let route = Route::new(label).map_err(at)?;
        let targets = routes
            .get(&route)
            .ok_or_else(|| at(invalid(format!("unknown unhandled route '{route}'"))))?;
        if !matches!(targets, Targets::Exit) {
            return Err(at(invalid(format!(
                "connected route '{route}' cannot be unhandled"
            ))));
        }
        if !exits.insert(label.as_str()) {
            return Err(at(invalid(format!("duplicate unhandled route '{route}'"))));
        }
    }
    if strict {
        // Diagnose missing edges in declaration order.
        for route in declared {
            if matches!(routes[route], Targets::Exit) && !exits.contains(route.as_str()) {
                return Err(invalid(format!(
                    "route '{route}' needs a target or an explicit unhandled exit"
                ))
                .at(format!("nodes[{node}].unhandled")));
            }
        }
    }
    Ok(routes)
}
