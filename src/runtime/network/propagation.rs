use std::collections::BTreeSet;

use crate::error::Error;
use crate::model::Cardinality;

use super::super::memory::FactHandle;
use super::budget::Visits;
use super::cardinality::{Frontier, Quantifier, Transition, is_alpha_only};
use super::evaluation::evaluate_condition;
use super::keys::{Evaluation as CandidateKey, Frontier as FrontierKey};
use super::state::State;
use super::topology::{Entry, PathId};

impl State<'_> {
    pub(super) fn rebuild_paths(&mut self, paths: &BTreeSet<PathId>) -> Result<(), Error> {
        let mut visits = Visits::new(self.limits.max_candidate_visits);
        for path_id in paths {
            #[cfg(test)]
            {
                self.rebuilds[path_id.0] += 1;
            }
            self.seed_path(*path_id, 0, &[])?;
            let pattern_count = self.network.paths[path_id.0].patterns.len();
            for pattern_index in 0..pattern_count {
                let fact_type = self.network.paths[path_id.0].patterns[pattern_index]
                    .fact_type
                    .clone();
                let candidates = self.memory.candidate_handles(&fact_type).to_vec();
                for candidate in candidates {
                    self.propagate(
                        Entry {
                            path: *path_id,
                            pattern_index,
                        },
                        candidate,
                        &mut visits,
                    )?;
                }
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
        let Some(stage) = self.network.paths[path_id.0].patterns.get(pattern_index) else {
            return Ok(());
        };
        let quantifier = match stage.cardinality {
            Cardinality::One => return Ok(()),
            Cardinality::Exists => Quantifier::Exists,
            Cardinality::Not => Quantifier::Not,
        };
        let key = FrontierKey::new(&self.network.paths[path_id.0], pattern_index, prefix);
        self.store_frontier(path_id, key, Frontier::Open { next_candidate: 0 })?;
        if quantifier == Quantifier::Not {
            self.seed_path(path_id, pattern_index + 1, prefix)?;
        }
        Ok(())
    }

    fn propagate(
        &mut self,
        entry: Entry,
        inserted: FactHandle,
        visits: &mut Visits,
    ) -> Result<(), Error> {
        let mut prefix = Vec::with_capacity(self.network.paths[entry.path.0].patterns.len());
        self.walk(entry, inserted, 0, &mut prefix, visits)
    }

    fn walk(
        &mut self,
        entry: Entry,
        inserted: FactHandle,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
        visits: &mut Visits,
    ) -> Result<(), Error> {
        let Some(stage) = self.network.paths[entry.path.0].patterns.get(pattern_index) else {
            return Ok(());
        };
        match stage.cardinality {
            Cardinality::One => self.walk_one(entry, inserted, pattern_index, prefix, visits),
            Cardinality::Exists => self.walk_quantified(
                entry,
                inserted,
                pattern_index,
                prefix,
                Quantifier::Exists,
                visits,
            ),
            Cardinality::Not => self.walk_quantified(
                entry,
                inserted,
                pattern_index,
                prefix,
                Quantifier::Not,
                visits,
            ),
        }
    }

    fn walk_one(
        &mut self,
        entry: Entry,
        inserted: FactHandle,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
        visits: &mut Visits,
    ) -> Result<(), Error> {
        let path = &self.network.paths[entry.path.0];
        let candidates = if pattern_index == entry.pattern_index {
            vec![inserted]
        } else {
            self.memory
                .candidate_handles(&path.patterns[pattern_index].fact_type)
                .to_vec()
        };
        let rule_id = path.terminal.rule_id.clone();

        for candidate in candidates {
            visits.visit(&rule_id)?;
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
                self.walk(entry, inserted, pattern_index + 1, prefix, visits)?;
                prefix.pop();
            }
        }
        Ok(())
    }

    fn walk_quantified(
        &mut self,
        entry: Entry,
        inserted: FactHandle,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
        quantifier: Quantifier,
        visits: &mut Visits,
    ) -> Result<(), Error> {
        let transition =
            self.advance_frontier(entry.path, pattern_index, prefix, quantifier, visits)?;
        let continue_path = if pattern_index == entry.pattern_index {
            transition.activated()
        } else {
            transition.output()
        };
        if continue_path {
            self.walk(entry, inserted, pattern_index + 1, prefix, visits)?;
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
        let path = &self.network.paths[path_id.0];
        let key = FrontierKey::new(path, pattern_index, prefix);
        let mut frontier = self.derived[path_id.0]
            .frontiers
            .get(&key)
            .copied()
            .unwrap_or(Frontier::Open { next_candidate: 0 });
        if let Some(handle) = frontier.stopped_at() {
            debug_assert!(self.memory.fact(handle).is_some());
        }
        let before = frontier.output(quantifier);

        if let Frontier::Open { next_candidate } = frontier {
            let candidates = self
                .memory
                .candidate_handles(&path.patterns[pattern_index].fact_type)
                .to_vec();
            let mut next_candidate = next_candidate;
            frontier = Frontier::Open { next_candidate };
            while let Some(candidate) = candidates.get(next_candidate).copied() {
                visits.visit(&path.terminal.rule_id)?;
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

        let after = frontier.output(quantifier);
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
        let stage = &self.network.paths[path_id.0].patterns[pattern_index];
        let Some(condition) = stage.condition.as_ref() else {
            return Ok(true);
        };

        if is_alpha_only(Some(condition)) {
            let key = (pattern_index, candidate);
            if let Some(result) = self.derived[path_id.0].alpha_results.get(&key) {
                return result.clone();
            }
            let result = evaluate_condition(
                &self.network.paths[path_id.0],
                pattern_index,
                prefix,
                candidate,
                &self.memory,
            );
            self.derived[path_id.0]
                .alpha_results
                .insert(key, result.clone());
            return result;
        }

        evaluate_condition(
            &self.network.paths[path_id.0],
            pattern_index,
            prefix,
            candidate,
            &self.memory,
        )
    }
}
