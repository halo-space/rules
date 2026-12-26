use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::HashMap;

use serde_json::Value;

use super::Budget;
use super::ast::Path;
use super::path::{Node, Presence};
use crate::Error;
use crate::Fact;
use crate::model::{Bindings, compiled};

#[derive(Debug)]
pub(crate) struct Scope<'a> {
    pub(super) budget: &'a Budget,
    values: Cow<'a, HashMap<String, Value>>,
    facts: Bindings<'a, &'a Fact>,
    vars: HashMap<&'a str, Slot<'a>>,
}

#[derive(Debug)]
pub(super) struct Slot<'a> {
    pub var: &'a compiled::Var,
    pub value: OnceCell<Value>,
}

impl<'a> Scope<'a> {
    pub(crate) fn new(budget: &'a Budget) -> Self {
        Self {
            budget,
            values: Cow::Owned(HashMap::new()),
            facts: Bindings::Empty,
            vars: HashMap::new(),
        }
    }

    pub(crate) fn with(payloads: &'a HashMap<String, Value>, budget: &'a Budget) -> Self {
        Self {
            values: Cow::Borrowed(payloads),
            ..Self::new(budget)
        }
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
        // A reused join scope now represents a different candidate.
        for slot in self.vars.values_mut() {
            slot.value.take();
        }
    }

    pub(crate) fn bind_vars(&mut self, vars: &'a [compiled::Var]) {
        self.vars = vars
            .iter()
            .map(|var| {
                (
                    var.name.as_str(),
                    Slot {
                        var,
                        value: OnceCell::new(),
                    },
                )
            })
            .collect();
    }

    pub(super) fn pending(&self, path: &Path) -> Option<&Slot<'a>> {
        self.vars
            .get(path.root.as_str())
            .filter(|slot| slot.value.get().is_none())
    }

    fn node(&self, name: &str) -> Option<Node<'_>> {
        if let Some(fact) = self.facts.get(name) {
            return Some(Node::Fact(fact));
        }
        self.values
            .get(name)
            .or_else(|| self.vars.get(name)?.value.get())
            .map(Node::Json)
    }

    pub(super) fn read(&self, path: &Path) -> Result<Value, Error> {
        match self.node(&path.root) {
            Some(node) => node.read(path, self.budget.values),
            None => self.budget.values.checked(Value::Null),
        }
    }

    pub(super) fn presence(&self, path: &Path) -> Presence {
        self.node(&path.root)
            .map_or(Presence::Missing, |node| node.presence(path))
    }
}
