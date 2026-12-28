use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::Targets;
use crate::Route;

pub(crate) type Labels = Arc<HashSet<Route>>;

pub(crate) enum Routes {
    /// Factory declarations and graphs without a need for sharing.
    Local(HashMap<Route, Targets>),
    /// Fixed handlers share labels. Only connected routes need entries.
    Shared(Labels, HashMap<Route, Targets>),
    /// Keep a single outgoing edge inline.
    Direct(Labels, Route, usize),
}

impl Routes {
    pub(crate) fn get(&self, route: &Route) -> Option<(&Route, &[usize])> {
        let labels = match self {
            Self::Local(routes) => {
                return routes
                    .get_key_value(route)
                    .map(|(label, targets)| (label, targets.as_slice()));
            }
            Self::Shared(labels, routes) => {
                if let Some((label, targets)) = routes.get_key_value(route) {
                    return Some((label, targets.as_slice()));
                }
                labels
            }
            Self::Direct(labels, label, target) => {
                if label == route {
                    return Some((label, std::slice::from_ref(target)));
                }
                labels
            }
        };
        Some((labels.get(route)?, &[]))
    }

    /// Called only for labels in the component's declaration list.
    pub(crate) fn is_exit(&self, route: &Route) -> bool {
        match self {
            Self::Local(routes) => matches!(routes.get(route), Some(Targets::Exit)),
            Self::Shared(_, routes) => !routes.contains_key(route),
            Self::Direct(_, label, _) => label != route,
        }
    }

    pub(crate) fn exits<'a>(&self, declared: &'a [Route]) -> Vec<&'a Route> {
        let mut exits = match self {
            Self::Shared(_, routes) => Vec::with_capacity(declared.len() - routes.len()),
            Self::Direct(..) => Vec::with_capacity(declared.len() - 1),
            Self::Local(_) => Vec::new(),
        };
        exits.extend(declared.iter().filter(|label| self.is_exit(label)));
        exits
    }

    pub(super) fn edges(&self) -> usize {
        match self {
            Self::Direct(..) => 1,
            Self::Local(routes) | Self::Shared(_, routes) => routes
                .values()
                .map(|targets| targets.as_slice().len())
                .sum(),
        }
    }
}
