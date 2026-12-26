use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;

use serde_json::Value;

use super::Budget;
use super::ast::Path;
use super::path::{Node, Presence};
use super::slots::{Slot, Slots};
use crate::Error;
use crate::Fact;
use crate::model::{Bindings, compiled};

#[derive(Debug)]
pub(crate) struct Scope<'a> {
    pub(super) budget: &'a Budget,
    values: Cow<'a, HashMap<String, Value>>,
    // Only immutable inputs outliving the scope can occupy this slot.
    checked: Cell<Option<&'a Value>>,
    facts: Bindings<'a, &'a Fact>,
    slots: Option<Slots<'a>>,
}

impl<'a> Scope<'a> {
    pub(crate) fn new(budget: &'a Budget) -> Self {
        Self {
            budget,
            values: Cow::Owned(HashMap::new()),
            checked: Cell::new(None),
            facts: Bindings::Empty,
            slots: None,
        }
    }

    pub(crate) fn with(payloads: &'a HashMap<String, Value>, budget: &'a Budget) -> Self {
        Self {
            values: Cow::Borrowed(payloads),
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
        self.slots = vars.map(Slots::new);
    }

    pub(super) fn pending(&self, path: &Path) -> Option<Slot<'_>> {
        self.slots.as_ref()?.pending(&path.root)
    }

    fn input(&self, name: &str) -> Option<Node<'a>> {
        if let Some(fact) = self.facts.get(name) {
            return Some(Node::Fact(fact));
        }
        match self.values {
            Cow::Borrowed(values) => values.get(name).map(Node::Json),
            Cow::Owned(_) => None,
        }
    }

    fn local(&self, name: &str) -> Option<Node<'_>> {
        let value = match &self.values {
            Cow::Owned(values) => values.get(name),
            Cow::Borrowed(_) => None,
        };
        value
            .or_else(|| self.slots.as_ref()?.get(name))
            .map(Node::Json)
    }

    pub(super) fn read(&self, path: &Path) -> Result<Cow<'_, Value>, Error> {
        let node = if let Some(root) = self.input(&path.root) {
            match root.walk(path)? {
                Some(Node::Json(array @ Value::Array(_))) => return self.array(array),
                other => other,
            }
        } else if let Some(root) = self.local(&path.root) {
            root.walk(path)?
        } else {
            None
        };
        Node::read(node, self.budget.values)
    }

    fn array(&self, value: &'a Value) -> Result<Cow<'a, Value>, Error> {
        // Per-value limits are fixed. Argument and array construction still pay separately.
        if self
            .checked
            .get()
            .is_none_or(|last| !std::ptr::eq(last, value))
        {
            self.budget.values.check(value)?;
            self.checked.set(Some(value));
        }
        Ok(Cow::Borrowed(value))
    }

    pub(super) fn presence(&self, path: &Path) -> Presence {
        self.input(&path.root)
            .or_else(|| self.local(&path.root))
            .map_or(Presence::Missing, |node| node.presence(path))
    }
}
