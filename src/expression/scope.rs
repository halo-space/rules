use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;

use serde_json::Value;

use super::Budget;
use super::ast::Path;
use super::operand::Operand;
use super::path::{Node, Presence};
use super::slots::{Slot, Slots};
use crate::Error;
use crate::Fact;
use crate::model::compiled;

mod facts;
use facts::Facts;

#[derive(Debug)]
pub(crate) struct Scope<'a> {
    pub(super) budget: &'a Budget,
    values: Cow<'a, HashMap<String, Value>>,
    // Only immutable inputs outliving the scope can occupy this slot.
    checked: Cell<Option<&'a Value>>,
    facts: Facts<'a>,
    slots: Option<Slots<'a>>,
}

impl<'a> Scope<'a> {
    pub(crate) fn new(budget: &'a Budget) -> Self {
        Self {
            budget,
            values: Cow::Owned(HashMap::new()),
            checked: Cell::new(None),
            facts: Facts::default(),
            slots: None,
        }
    }

    pub(crate) fn with(
        payloads: &'a HashMap<String, Value>,
        budget: &'a Budget,
        width: usize,
    ) -> Self {
        Self {
            values: Cow::Borrowed(payloads),
            facts: Facts::new(width),
            ..Self::new(budget)
        }
    }

    /// Upper bound on the container depth of a successfully evaluated value.
    pub(crate) fn max_depth(&self) -> usize {
        self.budget.values.depth.min(crate::json::depth::MAX)
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }

    pub(crate) fn insert(&mut self, name: String, value: Value) {
        self.values.to_mut().insert(name, value);
    }

    pub(crate) fn into_values(self) -> HashMap<String, Value> {
        self.values.into_owned()
    }

    pub(crate) fn insert_fact(&mut self, binding: &'a str, fact: &'a Fact) {
        self.facts.insert(binding, fact);
        if let Some(slots) = &mut self.slots {
            slots.clear();
        }
    }

    pub(crate) fn bind_vars(&mut self, vars: Option<&'a compiled::Vars>) {
        self.slots = vars.map(|vars| Slots::new(vars, self.budget.vars));
    }

    pub(super) fn pending(&self, path: &Path) -> Option<Slot<'_, 'a>> {
        self.slots.as_ref()?.pending(&path.root)
    }

    fn root(&self, name: &str) -> Option<Node<'_, 'a>> {
        if let Some(fact) = self.facts.get(name) {
            return Some(Node::Fact(fact));
        }
        let payload = match &self.values {
            Cow::Borrowed(values) => values.get(name).map(Node::Input),
            Cow::Owned(values) => values.get(name).map(Node::Local),
        };
        payload.or_else(|| {
            Some(match self.slots.as_ref()?.get(name)? {
                Cow::Borrowed(value) => Node::Input(value),
                Cow::Owned(value) => Node::Local(value),
            })
        })
    }

    pub(super) fn read(&self, path: &Path) -> Result<Operand<'_, 'a>, Error> {
        let node = match self.root(&path.root) {
            Some(root) => root.walk(path)?,
            None => None,
        };
        if let Some(Node::Input(array @ Value::Array(_))) = node {
            return self.array(array);
        }
        Node::read(node, self.budget.values)
    }

    fn array(&self, value: &'a Value) -> Result<Operand<'_, 'a>, Error> {
        // Per-value limits are fixed. Argument and array construction still pay separately.
        if self
            .checked
            .get()
            .is_none_or(|last| !std::ptr::eq(last, value))
        {
            self.budget.values.check(value)?;
            self.checked.set(Some(value));
        }
        Ok(Operand::Input(value))
    }

    pub(super) fn presence(&self, path: &Path) -> Presence {
        self.root(&path.root)
            .map_or(Presence::Missing, |node| node.presence(path))
    }
}
