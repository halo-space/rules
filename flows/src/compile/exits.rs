use std::collections::HashSet;

use super::graph::Edge;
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
