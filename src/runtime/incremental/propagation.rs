use std::collections::BTreeSet;

use crate::error::Error;
use crate::model::Mode;

use super::super::memory::FactHandle;
use super::budget::Visits;
use super::keys::{Evaluation as CandidateKey, Frontier as FrontierKey};
use super::layout::{Entry, PathId};
use super::mode::{Frontier, Quantifier, Transition, is_alpha_only};
use super::predicate::evaluate_condition;
use super::store::State;

pub(super) type PropagationStates = BTreeSet<(PathId, usize, Vec<FactHandle>)>;

impl State<'_> {
    pub(super) fn rebuild_paths(&mut self, paths: &BTreeSet<PathId>) -> Result<(), Error> {
        let mut visits = Visits::new(self.limits.max_visits);
        let mut propagated = PropagationStates::new();
        for path_id in paths {
            #[cfg(test)]
            {
                self.rebuilds[path_id.0] += 1;
            }
            let entry = Entry {
                path: *path_id,
                pattern_index: 0,
            };
            self.seed_path(*path_id, 0, &[])?;
            let fact_type = self.index.paths[path_id.0].patterns[0].fact_type.clone();
            let candidates = self.memory.candidate_handles(&fact_type).to_vec();
            for candidate in candidates {
                self.visit_entry(entry, candidate, &mut visits, &mut propagated)?;
            }
            if self.index.paths[path_id.0].patterns[0].mode == Mode::Not
                && self.derived[path_id.0]
                    .frontiers
                    .get(&FrontierKey::new(&self.index.paths[path_id.0], 0, &[]))
                    .is_some_and(|frontier| frontier.active(Quantifier::Not))
            {
                let mut prefix = Vec::new();
                self.walk(entry, None, 1, &mut prefix, &mut visits, &mut propagated)?;
            }
        }
        Ok(())
    }

    fn seed_path(
        &mut self,
        path_id: PathId,
        pattern_index: usize,
        prefix: &[FactHandle],
    ) -> Result<(), Error> {
        let Some(stage) = self.index.paths[path_id.0].patterns.get(pattern_index) else {
            return Ok(());
        };
        let quantifier = match stage.mode {
            Mode::One => return Ok(()),
            Mode::Exists => Quantifier::Exists,
            Mode::Not => Quantifier::Not,
        };
        let key = FrontierKey::new(&self.index.paths[path_id.0], pattern_index, prefix);
        self.store_frontier(path_id, key, Frontier::Open { next_candidate: 0 })?;
        if quantifier == Quantifier::Not {
            self.seed_path(path_id, pattern_index + 1, prefix)?;
        }
        Ok(())
    }

    pub(super) fn visit_entry(
        &mut self,
        entry: Entry,
        inserted: FactHandle,
        visits: &mut Visits,
        propagated: &mut PropagationStates,
    ) -> Result<(), Error> {
        let mut prefix = Vec::with_capacity(self.index.paths[entry.path.0].patterns.len());
        self.walk(entry, Some(inserted), 0, &mut prefix, visits, propagated)
    }

    pub(super) fn walk(
        &mut self,
        entry: Entry,
        inserted: Option<FactHandle>,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
        visits: &mut Visits,
        propagated: &mut PropagationStates,
    ) -> Result<(), Error> {
        if pattern_index > entry.pattern_index
            && !propagated.insert((entry.path, pattern_index, prefix.clone()))
        {
            return Ok(());
        }
        let Some(stage) = self.index.paths[entry.path.0].patterns.get(pattern_index) else {
            return Ok(());
        };
        match stage.mode {
            Mode::One => self.walk_one(entry, inserted, pattern_index, prefix, visits, propagated),
            Mode::Exists | Mode::Not => {
                self.walk_quantified(entry, inserted, pattern_index, prefix, visits, propagated)
            }
        }
    }

    fn walk_one(
        &mut self,
        entry: Entry,
        inserted: Option<FactHandle>,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
        visits: &mut Visits,
        propagated: &mut PropagationStates,
    ) -> Result<(), Error> {
        let fact_type = self.index.paths[entry.path.0].patterns[pattern_index]
            .fact_type
            .clone();
        let candidates = match (pattern_index == entry.pattern_index, inserted) {
            (true, Some(inserted)) => {
                match self.lookup_candidates(entry.path, pattern_index, prefix) {
                    Some(candidates) if candidates.contains(&inserted) => vec![inserted],
                    Some(_) => Vec::new(),
                    None => vec![inserted],
                }
            }
            _ => self
                .lookup_candidates(entry.path, pattern_index, prefix)
                .unwrap_or_else(|| self.memory.candidate_handles(&fact_type).to_vec()),
        };
        let path = &self.index.paths[entry.path.0];
        let rule_id = path.terminal.rule_id.clone();

        for candidate in candidates {
            visits.visit(&rule_id).map_err(|error| {
                crate::runtime::condition::locate(error, path.terminal.sequence, pattern_index)
            })?;
            let key = CandidateKey::new(path, pattern_index, prefix, candidate);
            let result = if let Some(result) = self.derived[entry.path.0].evaluations.get(&key) {
                result.clone()
            } else {
                let result = self.evaluate(entry.path, pattern_index, prefix, candidate);
                self.store_evaluation(entry.path, key, result.clone())?;
                result
            };
            if matches!(result, Ok(true)) {
                prefix.push(candidate);
                self.walk(
                    entry,
                    inserted,
                    pattern_index + 1,
                    prefix,
                    visits,
                    propagated,
                )?;
                prefix.pop();
            }
        }
        Ok(())
    }

    fn walk_quantified(
        &mut self,
        entry: Entry,
        inserted: Option<FactHandle>,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
        visits: &mut Visits,
        propagated: &mut PropagationStates,
    ) -> Result<(), Error> {
        let quantifier = match self.index.paths[entry.path.0].patterns[pattern_index].mode {
            Mode::Exists => Quantifier::Exists,
            Mode::Not => Quantifier::Not,
            Mode::One => return Ok(()),
        };
        let transition =
            self.advance_frontier(entry.path, pattern_index, prefix, quantifier, visits)?;
        let continue_path = if inserted.is_some() && pattern_index == entry.pattern_index {
            transition.activated()
        } else {
            transition.active()
        };
        if continue_path {
            self.walk(
                entry,
                inserted,
                pattern_index + 1,
                prefix,
                visits,
                propagated,
            )?;
        }
        Ok(())
    }

    fn advance_frontier(
        &mut self,
        path_id: PathId,
        pattern_index: usize,
        prefix: &[FactHandle],
        quantifier: Quantifier,
        visits: &mut Visits,
    ) -> Result<Transition, Error> {
        let path = &self.index.paths[path_id.0];
        let key = FrontierKey::new(path, pattern_index, prefix);
        let mut frontier = self.derived[path_id.0]
            .frontiers
            .get(&key)
            .copied()
            .unwrap_or(Frontier::Open { next_candidate: 0 });
        if let Some(handle) = frontier.stopped_at() {
            debug_assert!(self.memory.fact(handle).is_some());
        }
        let before = frontier.active(quantifier);

        if let Frontier::Open { next_candidate } = frontier {
            let fact_type = path.patterns[pattern_index].fact_type.clone();
            let candidates = self
                .lookup_candidates(path_id, pattern_index, prefix)
                .unwrap_or_else(|| self.memory.candidate_handles(&fact_type).to_vec());
            let mut next_candidate = next_candidate;
            frontier = Frontier::Open { next_candidate };
            while let Some(candidate) = candidates.get(next_candidate).copied() {
                visits.visit(&path.terminal.rule_id).map_err(|error| {
                    crate::runtime::condition::locate(error, path.terminal.sequence, pattern_index)
                })?;
                let candidate_key = CandidateKey::new(path, pattern_index, prefix, candidate);
                let result =
                    if let Some(result) = self.derived[path_id.0].evaluations.get(&candidate_key) {
                        result.clone()
                    } else {
                        let result = self.evaluate(path_id, pattern_index, prefix, candidate);
                        self.store_evaluation(path_id, candidate_key, result.clone())?;
                        result
                    };
                next_candidate += 1;
                frontier = match result {
                    Ok(true) => Frontier::Witness { handle: candidate },
                    Ok(false) => Frontier::Open { next_candidate },
                    Err(_) => Frontier::Failed { handle: candidate },
                };
                if !matches!(frontier, Frontier::Open { .. }) {
                    break;
                }
            }
        }

        let after = frontier.active(quantifier);
        self.store_frontier(path_id, key, frontier)?;
        Ok(Transition::between(before, after))
    }

    fn evaluate(
        &mut self,
        path_id: PathId,
        pattern_index: usize,
        prefix: &[FactHandle],
        candidate: FactHandle,
    ) -> Result<bool, Error> {
        let stage = &self.index.paths[path_id.0].patterns[pattern_index];
        let Some(condition) = stage.condition.as_ref() else {
            return Ok(true);
        };

        if is_alpha_only(Some(condition)) {
            let key = (pattern_index, candidate);
            if let Some(result) = self.derived[path_id.0].alpha_results.get(&key) {
                return result.clone();
            }
            let result = evaluate_condition(
                &self.index.paths[path_id.0],
                pattern_index,
                prefix,
                candidate,
                &self.memory,
                &self.index.payloads,
            );
            self.log_alpha_result(path_id, key);
            self.derived[path_id.0]
                .alpha_results
                .insert(key, result.clone());
            return result;
        }

        evaluate_condition(
            &self.index.paths[path_id.0],
            pattern_index,
            prefix,
            candidate,
            &self.memory,
            &self.index.payloads,
        )
    }
}
