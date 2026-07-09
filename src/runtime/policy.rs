use crate::error::{Error, ErrorCode};

use super::hit::Hit;

pub(crate) fn apply(mut hits: Vec<Hit>, hit_policy: &str) -> Result<Vec<Hit>, Error> {
    sort(&mut hits);

    Ok(match normalize_hit_policy(hit_policy) {
        "all" => hits,
        "first" => hits.into_iter().take(1).collect(),
        "priority" => apply_priority(hits),
        "unique" => apply_unique(hits)?,
        other => unreachable!("hit policy should be validated before execution: {other}"),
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

fn normalize_hit_policy(hit_policy: &str) -> &str {
    if hit_policy.is_empty() {
        "all"
    } else {
        hit_policy
    }
}
