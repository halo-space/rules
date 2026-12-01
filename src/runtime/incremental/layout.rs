use std::collections::{BTreeSet, HashMap};

use crate::model::{HitPolicy, Plan, compiled};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CompileError {
    PatternCount { rule_id: String, count: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct PathId(pub(super) usize);

#[derive(Debug, Clone, Copy)]
pub(super) struct Entry {
    pub(super) path: PathId,
    pub(super) pattern_index: usize,
}

#[derive(Debug)]
pub(crate) struct Index {
    pub(super) entries: HashMap<String, Vec<Entry>>,
    pub(super) paths: Vec<Path>,
    pub(super) hit_policy: HitPolicy,
    pub(super) payloads: Vec<compiled::Payload>,
}

#[derive(Debug)]
pub(super) struct Path {
    pub(super) patterns: Vec<Stage>,
    pub(super) terminal: Terminal,
}

#[derive(Debug)]
pub(super) struct Stage {
    pub(super) fact_type: String,
    pub(super) binding: String,
    pub(super) cardinality: crate::model::Cardinality,
    pub(super) condition: Option<compiled::Condition>,
}

#[derive(Debug)]
pub(super) struct Terminal {
    pub(super) rule_index: usize,
    pub(super) rule_id: String,
    pub(super) salience: i32,
    pub(super) sequence: usize,
    pub(super) vars: Vec<compiled::Var>,
}

impl Index {
    pub(crate) fn compile(plan: &Plan) -> Result<Self, CompileError> {
        let mut entries: HashMap<String, Vec<Entry>> = HashMap::new();
        let mut paths = Vec::with_capacity(plan.rules().len());

        for (rule_index, rule) in plan.rules().iter().enumerate() {
            if rule.when.is_empty() {
                return Err(CompileError::PatternCount {
                    rule_id: rule.id.clone(),
                    count: rule.when.len(),
                });
            }
            let path_id = PathId(paths.len());
            let mut patterns = Vec::with_capacity(rule.when.len());
            for (pattern_index, pattern) in rule.when.iter().enumerate() {
                entries
                    .entry(pattern.fact_type.clone())
                    .or_default()
                    .push(Entry {
                        path: path_id,
                        pattern_index,
                    });
                patterns.push(Stage {
                    fact_type: pattern.fact_type.clone(),
                    binding: pattern.binding.clone(),
                    cardinality: pattern.cardinality,
                    condition: pattern.condition.clone(),
                });
            }
            paths.push(Path {
                patterns,
                terminal: Terminal {
                    rule_index,
                    rule_id: rule.id.clone(),
                    salience: rule.salience,
                    sequence: rule.sequence,
                    vars: rule.vars.clone(),
                },
            });
        }

        Ok(Self {
            entries,
            paths,
            hit_policy: plan.hit_policy(),
            payloads: plan.payloads().to_vec(),
        })
    }

    pub(super) fn affected_paths(&self, fact_type: &str) -> BTreeSet<PathId> {
        self.entries
            .get(fact_type)
            .into_iter()
            .flatten()
            .map(|entry| entry.path)
            .collect()
    }

    pub(super) fn all_paths(&self) -> BTreeSet<PathId> {
        (0..self.paths.len()).map(PathId).collect()
    }
}
