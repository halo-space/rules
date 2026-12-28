//! Translate borrowed observer rows into case-local identities. Names and
//! action descriptors borrow the inspected plan, never business payloads.
use std::collections::{BTreeMap, HashMap, HashSet};

use rules::{Engine, Observer, inspect::Action, observer::Hits};
use serde::Serialize;

use crate::Result;

#[derive(PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Hit<'a> {
    pub rule_id: &'a str,
    bindings: BTreeMap<&'a str, usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Step<'a> {
    pub rule_id: &'a str,
    #[serde(skip)]
    pub hit: usize,
    #[serde(flatten)]
    pub op: Op<'a>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(super) enum Op<'a> {
    Assign { target: &'a str },
    Event { name: &'a str },
    Invoke { name: &'a str },
}

pub(super) struct Index<'a> {
    names: HashSet<&'a str>,
    steps: HashMap<&'a str, Vec<Op<'a>>>,
}

impl<'a> Index<'a> {
    pub fn new(engine: &'a Engine) -> Self {
        let mut names = HashSet::new();
        let mut steps = HashMap::new();
        for rule in engine.inspect().rules {
            names.insert(rule.id);
            names.extend(rule.patterns.iter().map(|pattern| pattern.binding));
            let actions = rule.actions.into_iter().map(|action| match action {
                Action::Assign { target, .. } => Op::Assign { target },
                Action::Event { name, .. } => Op::Event { name },
                Action::Invoke { name, .. } => Op::Invoke { name },
            });
            steps.insert(rule.id, actions.collect());
        }
        Self { names, steps }
    }

    fn batch(&self, hits: Hits<'_>) -> std::result::Result<Vec<Hit<'a>>, &'static str> {
        // Many hits may share a very wide prefix inside the engine. Bound
        // expansion independently for each host snapshot, before insertion.
        let mut remaining = 1_000_000_usize;
        let mut rows = Vec::with_capacity(hits.rows().len());
        for (id, pairs) in hits.rows() {
            let mut bindings = BTreeMap::new();
            for (name, index) in pairs {
                remaining = remaining
                    .checked_sub(1)
                    .ok_or("comparison exceeds 1000000 binding entries per batch")?;
                let name = self.names.get(name).ok_or("unknown binding name")?;
                bindings.insert(*name, index);
            }
            rows.push(Hit {
                rule_id: self.names.get(id).ok_or("unknown rule ID")?,
                bindings,
            });
        }
        Ok(rows)
    }
}

#[derive(Default)]
pub(super) struct Trace<'a> {
    pub hits: Option<Vec<Hit<'a>>>,
    pub selected: Option<Vec<Hit<'a>>>,
    pub actions: Vec<Step<'a>>,
}

pub(super) struct Capture<'a> {
    index: &'a Index<'a>,
    trace: Trace<'a>,
    error: Option<&'static str>,
}

impl<'a> Capture<'a> {
    pub fn new(index: &'a Index<'a>) -> Self {
        Self {
            index,
            trace: Trace::default(),
            error: None,
        }
    }

    pub fn finish(self) -> Result<Trace<'a>> {
        if let Some(error) = self.error {
            return Err(error.into());
        }
        Ok(self.trace)
    }
}

impl Observer for Capture<'_> {
    fn on_matches(&mut self, hits: Hits<'_>) {
        match self.index.batch(hits) {
            Ok(rows) => self.trace.hits = Some(rows),
            Err(error) => self.error = Some(error),
        }
    }

    fn on_selection(&mut self, hits: Hits<'_>) {
        if self.error.is_none() {
            match self.index.batch(hits) {
                Ok(rows) => self.trace.selected = Some(rows),
                Err(error) => self.error = Some(error),
            }
        }
    }

    fn on_action(&mut self, id: &str, index: usize) {
        if self.error.is_some() {
            return;
        }
        let Some(op) = self.index.steps.get(id).and_then(|steps| steps.get(index)) else {
            self.error = Some("unknown completed action");
            return;
        };
        // Action zero starts the next selected hit. Skip hits with no actions.
        let start = self
            .trace
            .actions
            .last()
            .map_or(0, |prev| prev.hit + usize::from(index == 0));
        let selected = self.trace.selected.as_deref().unwrap_or_default();
        let Some((hit, row)) = selected
            .iter()
            .enumerate()
            .skip(start)
            .find(|(_, row)| row.rule_id == id)
        else {
            self.error = Some("action without selected hit");
            return;
        };
        self.trace.actions.push(Step {
            rule_id: row.rule_id,
            hit,
            op: *op,
        });
    }
}
