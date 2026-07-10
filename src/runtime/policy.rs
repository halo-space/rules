use crate::error::{Error, ErrorCode};
use crate::model::HitPolicy;

use super::hit::Hit;

pub(crate) fn apply_policy(mut hits: Vec<Hit>, hit_policy: HitPolicy) -> Result<Vec<Hit>, Error> {
    sort(&mut hits);

    Ok(match hit_policy {
        HitPolicy::All => hits,
        HitPolicy::First => hits.into_iter().take(1).collect(),
        HitPolicy::Priority => apply_priority(hits),
        HitPolicy::Unique => apply_unique(hits)?,
    })
}

fn sort(hits: &mut [Hit]) {
    hits.sort_by(|left, right| {
        right
            .salience
            .cmp(&left.salience)
            .then_with(|| left.sequence.cmp(&right.sequence))
            .then_with(|| left.binding_sequence.cmp(&right.binding_sequence))
    });
}

fn apply_priority(hits: Vec<Hit>) -> Vec<Hit> {
    let Some(max_salience) = hits.first().map(|hit| hit.salience) else {
        return Vec::new();
    };

    hits.into_iter()
        .filter(|hit| hit.salience == max_salience)
        .collect()
}

fn apply_unique(hits: Vec<Hit>) -> Result<Vec<Hit>, Error> {
    if hits.len() > 1 {
        return Err(Error::new(
            ErrorCode::HitPolicyConflict,
            format!(
                "unique hit policy expected at most one hit, got {}",
                hits.len()
            ),
        ));
    }

    Ok(hits)
}
