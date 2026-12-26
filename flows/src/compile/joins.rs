use std::collections::{HashMap, HashSet};

use super::graph::Edge;
use crate::Error;
use crate::definition::Definition;
use crate::error::invalid;
use crate::plan::Slots;

pub(super) fn compile(
    definition: &Definition,
    indexes: &HashMap<&str, usize>,
    edges: &[Vec<Edge>],
) -> Result<HashMap<usize, Slots>, Error> {
    let mut joins = HashMap::new();
    if !definition.nodes.iter().any(|node| node.join.is_some()) {
        return Ok(joins);
    }

    // Several routes from the same node still identify a single source.
    let mut incoming = vec![HashSet::new(); definition.nodes.len()];
    for (source, outgoing) in edges.iter().enumerate() {
        for edge in outgoing {
            if definition.nodes[edge.target].join.is_some() {
                incoming[edge.target].insert(source);
            }
        }
    }
    for (target, node) in definition.nodes.iter().enumerate() {
        let Some(names) = &node.join else { continue };
        let slots = slots(names, indexes, &incoming[target]).map_err(|error| {
            error
                .under(format!("nodes[{target}].join"))
                .at_node(&node.id)
        })?;
        joins.insert(target, slots);
    }
    Ok(joins)
}

fn slots(
    names: &[String],
    indexes: &HashMap<&str, usize>,
    incoming: &HashSet<usize>,
) -> Result<Slots, Error> {
    if names.len() < 2 {
        return Err(invalid("join needs at least two sources"));
    }
    let mut slots = Slots::new();
    for (slot, name) in names.iter().enumerate() {
        let at = |message| invalid(message).at(format!("[{slot}]"));
        let &source = indexes
            .get(name.as_str())
            .ok_or_else(|| at(format!("unknown join source '{name}'")))?;
        if !incoming.contains(&source) {
            return Err(at(format!("join source '{name}' has no incoming edge")));
        }
        if slots.insert(source, slot).is_some() {
            return Err(at(format!("duplicate join source '{name}'")));
        }
    }
    if slots.len() != incoming.len() {
        return Err(invalid("join omits an incoming source"));
    }
    Ok(slots)
}
