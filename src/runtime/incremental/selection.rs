use std::collections::BTreeMap;

use crate::error::{Error, ErrorCode};
use crate::model::{Cardinality, FactRef, Matched};

use super::super::hit::{Bindings, Hit};
use super::super::memory::FactHandle;
use super::super::policy::apply_policy;
use super::budget::{
    clone_prefixes, expanded_count, push_bounded, reserve_bounded, visit_candidate,
};
use super::cardinality::{is_alpha_only, quantifier, quantifier_active};
use super::keys::Evaluation as CandidateKey;
use super::layout::{Path, PathId};
use super::lookup::LookupIndex;
use super::predicate::{evaluate_condition, missing_handle_error};
use super::store::State;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Matches {
    pub(crate) matched: Vec<Matched>,
}

impl Matches {
    pub(crate) fn from_hits(
        hits: &[Hit],
        memory: &super::super::memory::Memory,
    ) -> Result<Self, Error> {
        let mut matched = Vec::with_capacity(hits.len());
        for hit in hits {
            let mut bindings = BTreeMap::new();
            for (binding, handle) in &hit.bindings {
                let fact = memory
                    .fact(*handle)
                    .ok_or_else(|| missing_handle_error("settled Hit handle does not resolve"))?;
                bindings.insert(
                    binding.clone(),
                    FactRef {
                        fact_type: fact.fact_type.clone(),
                        id: fact.id.clone(),
                    },
                );
            }
            matched.push(Matched {
                rule_id: hit.rule_id.clone(),
                bindings,
            });
        }
        Ok(Self { matched })
    }
}

fn build_bindings(
    path: &Path,
    handles: &[FactHandle],
    memory: &super::super::memory::Memory,
) -> Result<Bindings, Error> {
    let mut bindings = Bindings::new();
    let mut handles = handles.iter();
    for stage in &path.patterns {
        if stage.cardinality == Cardinality::One {
            let handle = handles.next().ok_or_else(|| {
                missing_handle_error("Hit is missing a cardinality-one FactHandle")
            })?;
            if memory.fact(*handle).is_none() {
                return Err(missing_handle_error("Hit FactHandle does not resolve"));
            }
            bindings.insert(stage.binding.clone(), *handle);
        }
    }
    if handles.next().is_some() {
        return Err(missing_handle_error("Hit has an unexpected FactHandle"));
    }
    Ok(bindings)
}

impl State<'_> {
    pub(crate) fn snapshot(&self) -> Result<Matches, Error> {
        let mut hits = Vec::new();
        let mut candidate_visits = 0usize;
        let mut lookups: std::collections::HashMap<(PathId, usize), Option<LookupIndex>> =
            std::collections::HashMap::new();

        for (path_index, path) in self.index.paths.iter().enumerate() {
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
                        &mut lookups,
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
                        &mut lookups,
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

        let hits = apply_policy(hits, self.index.hit_policy)?;
        Matches::from_hits(&hits, &self.memory)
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
        lookups: &mut std::collections::HashMap<(PathId, usize), Option<LookupIndex>>,
        candidate_visits: &mut usize,
    ) -> Result<Vec<Vec<FactHandle>>, Error> {
        let stage = &path.patterns[pattern_index];
        let mut next = Vec::new();
        for prefix in prefixes {
            let candidates = self
                .snapshot_lookup_candidates(path_index, pattern_index, prefix, lookups)
                .unwrap_or_else(|| self.memory.candidate_handles(&stage.fact_type).to_vec());
            for candidate in &candidates {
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

        if quantifier_active(quantifier, found) {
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
        lookups: &mut std::collections::HashMap<(PathId, usize), Option<LookupIndex>>,
        candidate_visits: &mut usize,
    ) -> Result<Vec<Vec<FactHandle>>, Error> {
        let stage = &path.patterns[pattern_index];
        let quantifier = quantifier(stage.cardinality).ok_or_else(|| {
            missing_handle_error("cardinality-one Pattern reached quantified settling")
                .with_rule_id(path.terminal.rule_id.clone())
        })?;
        let mut next = Vec::new();
        for prefix in prefixes {
            let mut found = false;
            let candidates = self
                .snapshot_lookup_candidates(path_index, pattern_index, prefix, lookups)
                .unwrap_or_else(|| self.memory.candidate_handles(&stage.fact_type).to_vec());
            for candidate in &candidates {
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
            if quantifier_active(quantifier, found) {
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

    fn snapshot_lookup_candidates(
        &self,
        path_id: usize,
        pattern_index: usize,
        prefix: &[FactHandle],
        lookups: &mut std::collections::HashMap<(PathId, usize), Option<LookupIndex>>,
    ) -> Option<Vec<FactHandle>> {
        let path_key = PathId(path_id);
        let path = &self.index.paths[path_id];
        let entry = lookups.entry((path_key, pattern_index)).or_insert_with(|| {
            let candidates = self
                .memory
                .candidate_handles(&path.patterns[pattern_index].fact_type);
            LookupIndex::build(path, pattern_index, candidates, &self.memory)
        });
        match entry {
            Some(index) => index
                .candidates(path, pattern_index, prefix, &self.memory)
                .map(<[FactHandle]>::to_vec),
            None => None,
        }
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
            .unwrap_or_else(|| {
                evaluate_condition(
                    path,
                    pattern_index,
                    &[],
                    handle,
                    &self.memory,
                    &self.payloads,
                )
            })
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
                        "missing index evaluation for rule `{}` Pattern {}",
                        path.terminal.rule_id, key.pattern_index
                    ),
                )
            })
    }
}
