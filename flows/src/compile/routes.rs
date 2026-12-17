use std::collections::{HashMap, HashSet};

use crate::error::invalid;
use crate::plan::Targets;
use crate::{Error, ErrorCode, Route};

use super::graph::Edge;

pub(super) fn index(
    declared: &[Route],
    edges: Vec<Edge>,
    unhandled: &[String],
    strict: bool,
) -> Result<HashMap<Route, Targets>, Error> {
    let mut routes = HashMap::with_capacity(declared.len());
    for route in declared {
        if routes.insert(route.clone(), Targets::Exit).is_some() {
            return Err(Error::new(
                ErrorCode::InvalidConfiguration,
                format!("component declares duplicate route '{route}'"),
            ));
        }
    }
    for edge in edges {
        let targets = routes.get_mut(&edge.route).ok_or_else(|| {
            Error::new(
                ErrorCode::UnsupportedRoute,
                format!("route '{}' is not declared by its component", edge.route),
            )
        })?;
        targets.push(edge.target);
    }

    let mut exits = HashSet::with_capacity(unhandled.len());
    for label in unhandled {
        let route = Route::new(label)?;
        let targets = routes
            .get(&route)
            .ok_or_else(|| invalid(format!("unknown unhandled route '{route}'")))?;
        if !matches!(targets, Targets::Exit) {
            return Err(invalid(format!(
                "connected route '{route}' cannot be unhandled"
            )));
        }
        if !exits.insert(label.as_str()) {
            return Err(invalid(format!("duplicate unhandled route '{route}'")));
        }
    }
    if strict {
        // Diagnose missing edges in declaration order.
        for route in declared {
            if matches!(routes[route], Targets::Exit) && !exits.contains(route.as_str()) {
                return Err(invalid(format!(
                    "route '{route}' needs a target or an explicit unhandled exit"
                )));
            }
        }
    }
    Ok(routes)
}
