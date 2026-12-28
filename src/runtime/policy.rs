use std::cmp::Reverse;

use crate::Error;
use crate::error::Code;
use crate::model::{Plan, Policy};

use super::hit::Hit;

/// The matcher already supplies the tie order for equal ranks.
pub(super) fn select<'a>(mut hits: Vec<Hit<'a>>, plan: &Plan) -> Result<Vec<Hit<'a>>, Error> {
    let policy = plan.policy();
    if hits.len() < 2 || (plan.uniform_rank() && matches!(policy, Policy::All | Policy::Priority)) {
        return Ok(hits);
    }

    match policy {
        Policy::All => hits.sort_by_key(|hit| Reverse(hit.rule.rank)),
        Policy::First => {
            // min_by_key returns the first occurrence on ties.
            if let Some((best, _)) = hits
                .iter()
                .enumerate()
                .min_by_key(|(_, hit)| Reverse(hit.rule.rank))
            {
                hits.swap(0, best);
                hits.truncate(1);
            }
        }
        Policy::Priority => {
            if let Some(rank) = hits.iter().map(|hit| hit.rule.rank).max() {
                hits.retain(|hit| hit.rule.rank == rank);
            }
        }
        Policy::Unique => {
            return Err(Error::new(
                Code::PolicyConflict,
                format!(
                    "unique hit policy expected at most one hit, got {}",
                    hits.len()
                ),
            ));
        }
    }
    Ok(hits)
}

#[cfg(test)]
mod cost;
