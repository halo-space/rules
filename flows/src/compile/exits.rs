use std::collections::HashSet;

use super::graph::Edge;
use crate::plan::Routes;
use crate::{Error, Route, definition::Node, error::invalid};

pub(super) fn check(nodes: &[Node], edges: &[Vec<Edge>]) -> Result<(), Error> {
    for (index, (node, outgoing)) in nodes.iter().zip(edges).enumerate() {
        if node.unhandled.is_empty() {
            continue;
        }
        let connected: HashSet<_> = outgoing.iter().map(|edge| edge.route.as_str()).collect();
        let mut seen = HashSet::new();
        for (slot, label) in node.unhandled.iter().enumerate() {
            let at = |error: Error| {
                error
                    .at(format!("nodes[{index}].unhandled[{slot}]"))
                    .at_node(&node.id)
            };
            Route::check(label).map_err(at)?;
            if connected.contains(label.as_str()) {
                return Err(at(invalid(format!(
                    "connected route '{label}' cannot be unhandled"
                ))));
            }
            if !seen.insert(label.as_str()) {
                return Err(at(invalid(format!("duplicate unhandled route '{label}'"))));
            }
        }
    }
    Ok(())
}

pub(super) fn coverage(
    node: usize,
    declared: &[Route],
    routes: &Routes,
    unhandled: &[String],
    strict: bool,
) -> Result<(), Error> {
    let mut unknown: HashSet<_> = unhandled.iter().map(String::as_str).collect();
    let mut missing = None;
    for route in declared {
        let listed = unknown.remove(route.as_str());
        if strict && !listed && missing.is_none() && routes.is_exit(route) {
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
