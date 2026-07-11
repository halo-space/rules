use std::collections::{BTreeMap, HashMap, HashSet};

use crate::error::{Error, ErrorCode};
use crate::limits::{Limits, resource_limit_error};
use crate::model::{Cardinality, Fact};

use super::super::input::validate_fact;
use super::super::memory::{FactHandle, Memory};
use super::cardinality::{Frontier, Quantifier, Transition, is_alpha_only};
use super::evaluation::evaluate_condition;
use super::keys::{Evaluation as CandidateKey, Frontier as FrontierKey};
use super::topology::{Entry, Network, PathId};

#[derive(Debug)]
pub(crate) struct State<'a> {
    pub(super) network: &'a Network,
    pub(super) memory: Memory,
    identities: HashSet<(String, String)>,
    pub(super) evaluations: BTreeMap<CandidateKey, Result<bool, Error>>,
    frontiers: BTreeMap<FrontierKey, Frontier>,
    pub(super) alpha_results: HashMap<(usize, usize, FactHandle), Result<bool, Error>>,
    pub(super) limits: Limits,
}

impl<'a> State<'a> {
    pub(crate) fn new(network: &'a Network, limits: Limits) -> Self {
        let mut state = Self {
            network,
            memory: Memory::empty(),
            identities: HashSet::new(),
            evaluations: BTreeMap::new(),
            frontiers: BTreeMap::new(),
            alpha_results: HashMap::new(),
            limits,
        };
        state.seed_empty_frontiers();
        state
    }

    #[cfg(test)]
    pub(super) fn evaluation_count(&self) -> usize {
        self.evaluations.len()
    }

    pub(crate) fn insert(&mut self, fact: Fact) -> Result<(), Error> {
        let attempted = self
            .identities
            .len()
            .checked_add(1)
            .ok_or_else(|| resource_limit_error("facts", self.limits.max_facts, usize::MAX))?;
        if attempted > self.limits.max_facts {
            return Err(resource_limit_error(
                "facts",
                self.limits.max_facts,
                attempted,
            ));
        }

        validate_fact(&fact)?;
        let identity = (fact.fact_type.clone(), fact.id.clone());
        if !self.identities.insert(identity.clone()) {
            return Err(Error::new(
                ErrorCode::DuplicateFactId,
                format!("duplicate fact identity: {}:{}", identity.0, identity.1),
            ));
        }

        let fact_type = fact.fact_type.clone();
        let handle = self.memory.insert(fact);
        let entries = self
            .network
            .entries
            .get(&fact_type)
            .cloned()
            .unwrap_or_default();

        for entry in entries {
            self.propagate(entry, handle)?;
        }

        Ok(())
    }

    fn seed_empty_frontiers(&mut self) {
        for path_index in 0..self.network.paths.len() {
            self.seed_path(PathId(path_index), 0, &[]);
        }
    }

    fn seed_path(&mut self, path_id: PathId, pattern_index: usize, prefix: &[FactHandle]) {
        let Some(stage) = self.network.paths[path_id.0].patterns.get(pattern_index) else {
            return;
        };
        let quantifier = match stage.cardinality {
            Cardinality::One => return,
            Cardinality::Exists => Quantifier::Exists,
            Cardinality::Not => Quantifier::Not,
        };
        let key = FrontierKey::new(&self.network.paths[path_id.0], pattern_index, prefix);
        self.frontiers
            .entry(key)
            .or_insert(Frontier::Open { next_candidate: 0 });
        if quantifier == Quantifier::Not {
            self.seed_path(path_id, pattern_index + 1, prefix);
        }
    }

    fn propagate(&mut self, entry: Entry, inserted: FactHandle) -> Result<(), Error> {
        let mut prefix = Vec::with_capacity(self.network.paths[entry.path.0].patterns.len());
        self.walk(entry, inserted, 0, &mut prefix)
    }

    fn walk(
        &mut self,
        entry: Entry,
        inserted: FactHandle,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
    ) -> Result<(), Error> {
        let Some(stage) = self.network.paths[entry.path.0].patterns.get(pattern_index) else {
            return Ok(());
        };
        match stage.cardinality {
            Cardinality::One => self.walk_one(entry, inserted, pattern_index, prefix),
            Cardinality::Exists => {
                self.walk_quantified(entry, inserted, pattern_index, prefix, Quantifier::Exists)
            }
            Cardinality::Not => {
                self.walk_quantified(entry, inserted, pattern_index, prefix, Quantifier::Not)
            }
        }
    }

    fn walk_one(
        &mut self,
        entry: Entry,
        inserted: FactHandle,
        pattern_index: usize,
        prefix: &mut Vec<FactHandle>,
    ) -> Result<(), Error> {
        let path = &self.network.paths[entry.path.0];
        let candidates = if pattern_index == entry.pattern_index {
            vec![inserted]
        } else {
            self.memory
                .candidate_handles(&path.patterns[pattern_index].fact_type)
                .to_vec()
        };

        for candidate in candidates {
            let key = CandidateKey::new(path, pattern_index, prefix, candidate);
            let result = if let Some(result) = self.evaluations.get(&key) {
                result.clone()
            } else {
                let result = self.evaluate(entry.path, pattern_index, prefix, candidate);
                self.evaluations.insert(key, result.clone());
                result
            };
            if matches!(result, Ok(true)) {
                prefix.push(candidate);
                self.walk(entry, inserted, pattern_index + 1, prefix)?;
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
    ) -> Result<(), Error> {
        let transition = self.advance_frontier(entry.path, pattern_index, prefix, quantifier);
        let continue_path = if pattern_index == entry.pattern_index {
            transition.activated()
        } else {
            transition.output()
        };
        if continue_path {
            self.walk(entry, inserted, pattern_index + 1, prefix)?;
        }
        Ok(())
    }

    fn advance_frontier(
        &mut self,
        path_id: PathId,
        pattern_index: usize,
        prefix: &[FactHandle],
        quantifier: Quantifier,
    ) -> Transition {
        let path = &self.network.paths[path_id.0];
        let key = FrontierKey::new(path, pattern_index, prefix);
        let mut frontier = self
            .frontiers
            .remove(&key)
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
                let candidate_key = CandidateKey::new(path, pattern_index, prefix, candidate);
                let result = if let Some(result) = self.evaluations.get(&candidate_key) {
                    result.clone()
                } else {
                    let result = self.evaluate(path_id, pattern_index, prefix, candidate);
                    self.evaluations.insert(candidate_key, result.clone());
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
        self.frontiers.insert(key, frontier);
        Transition::between(before, after)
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
            let key = (
                self.network.paths[path_id.0].terminal.rule_index,
                pattern_index,
                candidate,
            );
            if let Some(result) = self.alpha_results.get(&key) {
                return result.clone();
            }
            let result = evaluate_condition(
                &self.network.paths[path_id.0],
                pattern_index,
                prefix,
                candidate,
                &self.memory,
            );
            self.alpha_results.insert(key, result.clone());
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
