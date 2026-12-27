use std::collections::HashSet;

use crate::expression::{Segment, equality_paths};
use crate::model::compiled::{Lookup, Predicate};

/// Only the leading equalities are eligible. Deduplicate their oriented
/// paths before copying them, without rewriting the predicates themselves.
pub(super) fn extract(
    predicates: &[Predicate],
    binding: &str,
    exposed: &HashSet<&str>,
) -> Vec<Lookup> {
    let mut seen = HashSet::new();
    predicates
        .iter()
        .map_while(|predicate| {
            let Predicate::Join(expr) = predicate else {
                return None;
            };
            let (a, b) = equality_paths(expr)?;
            let (current, previous) = if a.root == binding { (a, b) } else { (b, a) };
            (current.root == binding && exposed.contains(previous.root.as_str()))
                .then_some((current, previous))
        })
        .filter(|pair| seen.insert(*pair))
        .map_while(|(current, previous)| {
            Some(Lookup {
                current: fields(&current.fields, &current.optional)?,
                binding: previous.root.clone(),
                previous: fields(&previous.fields, &previous.optional)?,
            })
        })
        .collect()
}

fn fields(path: &[Segment], optional: &[bool]) -> Option<Vec<String>> {
    if path.is_empty() || optional.len() != path.len() || optional.iter().any(|safe| *safe) {
        return None;
    }
    path.iter()
        .map(|field| match field {
            Segment::Field(field) => Some(field.clone()),
            Segment::Index(_) | Segment::Key(_) => None,
        })
        .collect()
}
