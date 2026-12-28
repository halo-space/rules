//! Translate borrowed observer rows into case-local identities. Names and
//! action descriptors borrow the inspected plan, never business payloads.
use std::collections::HashMap;

use rules::{Engine, Mode, Observer, inspect::Action, observer::Hits};
use serde::Serialize;

use super::bindings::{Batch, Bindings, Layout};
use crate::Result;

#[derive(PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Hit<'a> {
    pub rule_id: &'a str,
    bindings: Bindings<'a>,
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

struct Rule<'a> {
    layout: Layout<'a>,
    steps: Vec<Op<'a>>,
}

pub(super) struct Index<'a> {
    rules: HashMap<&'a str, Rule<'a>>,
}

impl<'a> Index<'a> {
    pub fn new(engine: &'a Engine) -> Self {
        let mut rules = HashMap::new();
        for rule in engine.inspect().rules {
            let names = rule
                .patterns
                .iter()
                .filter(|pattern| pattern.mode == Mode::One)
                .map(|pattern| pattern.binding);
            let layout = Layout::new(names);
            let steps = rule
                .actions
                .into_iter()
                .map(|action| match action {
                    Action::Assign { target, .. } => Op::Assign { target },
                    Action::Event { name, .. } => Op::Event { name },
                    Action::Invoke { name, .. } => Op::Invoke { name },
                })
                .collect();
            rules.insert(rule.id, Rule { layout, steps });
        }
        Self { rules }
    }

    fn batch(&'a self, hits: Hits<'_>) -> std::result::Result<Vec<Hit<'a>>, &'static str> {
        let mut batch = Batch::new();
        let mut rows: Vec<Hit<'a>> = Vec::with_capacity(hits.rows().len());
        for (id, pairs) in hits.rows() {
            let (&rule_id, rule) = self.rules.get_key_value(id).ok_or("unknown rule ID")?;
            let previous = rows.last().map(|row| &row.bindings);
            let bindings = batch.capture(&rule.layout, pairs, previous)?;
            rows.push(Hit { rule_id, bindings });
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
        let Some(op) = self
            .index
            .rules
            .get(id)
            .and_then(|rule| rule.steps.get(index))
        else {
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
