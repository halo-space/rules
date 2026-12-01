use crate::error::{Error, ErrorCode};
use crate::model::Policy;

use super::hit::Hit;

pub(crate) fn apply_policy(mut hits: Vec<Hit>, policy: Policy) -> Result<Vec<Hit>, Error> {
    sort(&mut hits);

    Ok(match policy {
        Policy::All => hits,
        Policy::First => hits.into_iter().take(1).collect(),
        Policy::Priority => apply_priority(hits),
        Policy::Unique => apply_unique(hits)?,
    })
}

fn sort(hits: &mut [Hit]) {
    hits.sort_by(|left, right| {
        right
            .rank
            .cmp(&left.rank)
            .then_with(|| left.sequence.cmp(&right.sequence))
            .then_with(|| left.binding_sequence.cmp(&right.binding_sequence))
    });
}

fn apply_priority(hits: Vec<Hit>) -> Vec<Hit> {
    let Some(max_rank) = hits.first().map(|hit| hit.rank) else {
        return Vec::new();
    };

    hits.into_iter()
        .filter(|hit| hit.rank == max_rank)
        .collect()
}

fn apply_unique(hits: Vec<Hit>) -> Result<Vec<Hit>, Error> {
    if hits.len() > 1 {
        return Err(Error::new(
            ErrorCode::PolicyConflict,
            format!(
                "unique hit policy expected at most one hit, got {}",
                hits.len()
            ),
        ));
    }

    Ok(hits)
}
