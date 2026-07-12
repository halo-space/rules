use crate::model::{Cardinality, compiled};

use super::super::memory::FactHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Quantifier {
    Exists,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Frontier {
    Open { next_candidate: usize },
    Witness { handle: FactHandle },
    Failed { handle: FactHandle },
}

impl Frontier {
    pub(super) const fn active(self, quantifier: Quantifier) -> bool {
        matches!(
            (quantifier, self),
            (Quantifier::Exists, Self::Witness { .. }) | (Quantifier::Not, Self::Open { .. })
        )
    }

    pub(super) const fn stopped_at(self) -> Option<FactHandle> {
        match self {
            Self::Open { .. } => None,
            Self::Witness { handle } | Self::Failed { handle } => Some(handle),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Transition {
    Stable { active: bool },
    Activated,
    Deactivated,
}

impl Transition {
    pub(super) const fn between(before: bool, after: bool) -> Self {
        match (before, after) {
            (false, true) => Self::Activated,
            (true, false) => Self::Deactivated,
            (false, false) | (true, true) => Self::Stable { active: after },
        }
    }

    pub(super) const fn active(self) -> bool {
        match self {
            Self::Stable { active } => active,
            Self::Activated => true,
            Self::Deactivated => false,
        }
    }

    pub(super) const fn activated(self) -> bool {
        matches!(self, Self::Activated)
    }
}

pub(super) fn is_alpha_only(condition: Option<&compiled::Condition>) -> bool {
    condition.is_some_and(|condition| {
        condition
            .predicates
            .iter()
            .all(|predicate| matches!(predicate, compiled::Predicate::Alpha(_)))
    })
}

pub(super) const fn quantifier(cardinality: Cardinality) -> Option<Quantifier> {
    match cardinality {
        Cardinality::One => None,
        Cardinality::Exists => Some(Quantifier::Exists),
        Cardinality::Not => Some(Quantifier::Not),
    }
}

pub(super) const fn quantifier_active(quantifier: Quantifier, found: bool) -> bool {
    match quantifier {
        Quantifier::Exists => found,
        Quantifier::Not => !found,
    }
}
