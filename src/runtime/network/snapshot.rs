use std::collections::BTreeMap;

use crate::error::{Error, ErrorCode};
use crate::model::{Cardinality, FactRef, Matched};

use super::super::hit::Hit;
use super::super::memory::FactHandle;
use super::super::policy::apply_policy;
use super::budget::{
    clone_prefixes, expanded_count, push_bounded, reserve_bounded, visit_candidate,
};
use super::cardinality::{is_alpha_only, quantified_output, quantifier};
use super::evaluation::{build_bindings, evaluate_condition, missing_handle_error};
use super::keys::Evaluation as CandidateKey;
use super::state::State;
use super::topology::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MatchSnapshot {
    pub(crate) matched: Vec<Matched>,
}

impl MatchSnapshot {
    pub(crate) fn from_hits(hits: &[Hit], memory: &super::super::memory::Memory) -> Self {
        let matched = hits
            .iter()
            .map(|hit| Matched {
                rule_id: hit.rule_id.clone(),
                bindings: hit
                    .bindings
                    .iter()
                    .map(|(binding, handle)| {
                        let fact = memory
                            .fact(*handle)
                            .expect("settled Hit handle must resolve through Memory");
                        (
                            binding.clone(),
                            FactRef {
                                fact_type: fact.fact_type.clone(),
                                id: fact.id.clone(),
                            },
                        )
                    })
                    .collect::<BTreeMap<_, _>>(),
            })
            .collect();
        Self { matched }
    }
}

impl State<'_> {
    pub(crate) fn snapshot(&self) -> Result<MatchSnapshot, Error> {
        let mut hits = Vec::new();
        let mut candidate_visits = 0usize;

        for (path_index, path) in self.network.paths.iter().enumerate() {
            let mut prefixes = vec![Vec::new()];
            for pattern_index in 0..path.patterns.len() {
                if prefixes.is_empty() {
                    break;
                }
                let stage = &path.patterns[pattern_index];
                prefixes = match (stage.cardinality, is_alpha_only(stage.condition.as_ref())) {
                    (Cardinality::One, true) => self.settle_alpha_one(
                        path_index,
                        path,
                        pattern_index,
                        &prefixes,
                        &mut candidate_visits,
                    )?,
                    (Cardinality::One, false) => self.settle_one(
                        path_index,
                        path,
                        pattern_index,
                        &prefixes,
                        &mut candidate_visits,
                    )?,
                    (Cardinality::Exists | Cardinality::Not, true) => self
                        .settle_alpha_quantified(
                            path_index,
                            path,
                            pattern_index,
                            &prefixes,
                            &mut candidate_visits,
                        )?,
                    (Cardinality::Exists | Cardinality::Not, false) => self.settle_quantified(
                        path_index,
                        path,
                        pattern_index,
                        &prefixes,
                        &mut candidate_visits,
                    )?,
                };
            }

            reserve_bounded(&mut hits, prefixes.len(), self.limits.max_hits, "hits")
                .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
            for (binding_sequence, handles) in prefixes.into_iter().enumerate() {
                hits.push(Hit {
                    rule_index: path.terminal.rule_index,
                    rule_id: path.terminal.rule_id.clone(),
                    salience: path.terminal.salience,
                    sequence: path.terminal.sequence,
                    binding_sequence,
                    bindings: build_bindings(path, &handles, &self.memory)
                        .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?,
                });
            }
        }

        let hits = apply_policy(hits, self.network.hit_policy)?;
        Ok(MatchSnapshot::from_hits(&hits, &self.memory))
    }

    fn settle_alpha_one(
        &self,
        path_index: usize,
        path: &Path,
        pattern_index: usize,
        prefixes: &[Vec<FactHandle>],
        candidate_visits: &mut usize,
    ) -> Result<Vec<Vec<FactHandle>>, Error> {
        let stage = &path.patterns[pattern_index];
        let mut matched = Vec::new();
        for handle in self.memory.candidate_handles(&stage.fact_type) {
            visit_candidate(
                candidate_visits,
                self.limits.max_candidate_visits,
                &path.terminal.rule_id,
            )?;
            if self
                .alpha_result(path_index, pattern_index, *handle, path)
                .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?
            {
                push_bounded(
                    &mut matched,
                    *handle,
                    self.limits.max_bindings,
                    "partial bindings",
                )
                .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
            }
        }

        let count = expanded_count(prefixes.len(), matched.len(), self.limits.max_bindings)
            .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
        let mut next = Vec::new();
        reserve_bounded(
            &mut next,
            count,
            self.limits.max_bindings,
            "partial bindings",
        )
        .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
        for prefix in prefixes {
            for handle in &matched {
                let mut next_prefix = prefix.clone();
                next_prefix.push(*handle);
                next.push(next_prefix);
            }
        }
        Ok(next)
    }

    fn settle_one(
        &self,
        path_index: usize,
        path: &Path,
        pattern_index: usize,
        prefixes: &[Vec<FactHandle>],
        candidate_visits: &mut usize,
    ) -> Result<Vec<Vec<FactHandle>>, Error> {
        let stage = &path.patterns[pattern_index];
        let candidates = self.memory.candidate_handles(&stage.fact_type);
        let mut next = Vec::new();
        for prefix in prefixes {
            for candidate in candidates {
                visit_candidate(
                    candidate_visits,
                    self.limits.max_candidate_visits,
                    &path.terminal.rule_id,
                )?;
                let key = CandidateKey {
                    rule_index: path.terminal.rule_index,
                    pattern_index,
                    prefix: prefix.clone(),
                    candidate: *candidate,
                };
                let result = self
                    .evaluation(path_index, &key, path)
                    .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
                match result {
                    Ok(true) => {
                        let mut next_prefix = prefix.clone();
                        next_prefix.push(*candidate);
                        push_bounded(
                            &mut next,
                            next_prefix,
                            self.limits.max_bindings,
                            "partial bindings",
                        )
                        .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        return Err(error.with_rule_id(path.terminal.rule_id.clone()));
                    }
                }
            }
        }
        Ok(next)
    }

    fn settle_alpha_quantified(
        &self,
        path_index: usize,
        path: &Path,
        pattern_index: usize,
        prefixes: &[Vec<FactHandle>],
        candidate_visits: &mut usize,
    ) -> Result<Vec<Vec<FactHandle>>, Error> {
        let stage = &path.patterns[pattern_index];
        let quantifier = quantifier(stage.cardinality).ok_or_else(|| {
            missing_handle_error("cardinality-one Pattern reached quantified settling")
                .with_rule_id(path.terminal.rule_id.clone())
        })?;
        let mut found = false;
        for candidate in self.memory.candidate_handles(&stage.fact_type) {
            visit_candidate(
                candidate_visits,
                self.limits.max_candidate_visits,
                &path.terminal.rule_id,
            )?;
            if self
                .alpha_result(path_index, pattern_index, *candidate, path)
                .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?
            {
                found = true;
                break;
            }
        }

        if quantified_output(quantifier, found) {
            clone_prefixes(prefixes, self.limits.max_bindings)
                .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))
        } else {
            Ok(Vec::new())
        }
    }

    fn settle_quantified(
        &self,
        path_index: usize,
        path: &Path,
        pattern_index: usize,
        prefixes: &[Vec<FactHandle>],
        candidate_visits: &mut usize,
    ) -> Result<Vec<Vec<FactHandle>>, Error> {
        let stage = &path.patterns[pattern_index];
        let quantifier = quantifier(stage.cardinality).ok_or_else(|| {
            missing_handle_error("cardinality-one Pattern reached quantified settling")
                .with_rule_id(path.terminal.rule_id.clone())
        })?;
        let candidates = self.memory.candidate_handles(&stage.fact_type);
        let mut next = Vec::new();
        for prefix in prefixes {
            let mut found = false;
            for candidate in candidates {
                visit_candidate(
                    candidate_visits,
                    self.limits.max_candidate_visits,
                    &path.terminal.rule_id,
                )?;
                let key = CandidateKey {
                    rule_index: path.terminal.rule_index,
                    pattern_index,
                    prefix: prefix.clone(),
                    candidate: *candidate,
                };
                let result = self
                    .evaluation(path_index, &key, path)
                    .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
                match result {
                    Ok(true) => {
                        found = true;
                        break;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        return Err(error.with_rule_id(path.terminal.rule_id.clone()));
                    }
                }
            }
            if quantified_output(quantifier, found) {
                push_bounded(
                    &mut next,
                    prefix.clone(),
                    self.limits.max_bindings,
                    "partial bindings",
                )
                .map_err(|error| error.with_rule_id(path.terminal.rule_id.clone()))?;
            }
        }
        Ok(next)
    }

    fn alpha_result(
        &self,
        path_index: usize,
        pattern_index: usize,
        handle: FactHandle,
        path: &Path,
    ) -> Result<bool, Error> {
        let key = (pattern_index, handle);
        self.derived[path_index]
            .alpha_results
            .get(&key)
            .cloned()
            .unwrap_or_else(|| evaluate_condition(path, pattern_index, &[], handle, &self.memory))
    }

    fn evaluation(
        &self,
        path_index: usize,
        key: &CandidateKey,
        path: &Path,
    ) -> Result<Result<bool, Error>, Error> {
        self.derived[path_index]
            .evaluations
            .get(key)
            .cloned()
            .ok_or_else(|| {
                Error::new(
                    ErrorCode::InvalidFact,
                    format!(
                        "missing network evaluation for rule `{}` Pattern {}",
                        path.terminal.rule_id, key.pattern_index
                    ),
                )
            })
    }
}
