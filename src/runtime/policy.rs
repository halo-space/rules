use crate::Error;
use crate::error::Code;
use crate::model::Policy;

use super::hit::Hit;

pub(super) fn apply_policy(mut hits: Vec<Hit<'_>>, policy: Policy) -> Result<Vec<Hit<'_>>, Error> {
    sort(&mut hits);

    Ok(match policy {
        Policy::All => hits,
        Policy::First => hits.into_iter().take(1).collect(),
        Policy::Priority => apply_priority(hits),
        Policy::Unique => apply_unique(hits)?,
    })
}

fn sort(hits: &mut [Hit<'_>]) {
    hits.sort_by(|left, right| {
        right
            .rule
            .rank
            .cmp(&left.rule.rank)
            .then_with(|| left.rule.sequence.cmp(&right.rule.sequence))
            .then_with(|| left.binding_sequence.cmp(&right.binding_sequence))
    });
}

fn apply_priority(hits: Vec<Hit<'_>>) -> Vec<Hit<'_>> {
    let Some(max_rank) = hits.first().map(|hit| hit.rule.rank) else {
        return Vec::new();
    };

    hits.into_iter()
        .filter(|hit| hit.rule.rank == max_rank)
        .collect()
}

fn apply_unique(hits: Vec<Hit<'_>>) -> Result<Vec<Hit<'_>>, Error> {
    if hits.len() > 1 {
        return Err(Error::new(
            Code::PolicyConflict,
            format!(
                "unique hit policy expected at most one hit, got {}",
                hits.len()
            ),
        ));
    }

    Ok(hits)
}
