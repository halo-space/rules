use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::HashMap;

use serde_json::Value;

use super::Calls;
use super::ast::Path;
use super::path::{Node, Presence};
use crate::error::Error;
use crate::model::{Fact, compiled};

#[derive(Debug, Default)]
pub(crate) struct Scope<'a> {
    pub(super) calls: Option<&'a Calls>,
    values: Cow<'a, HashMap<String, Value>>,
    facts: HashMap<&'a str, &'a Fact>,
    vars: HashMap<&'a str, Slot<'a>>,
}

#[derive(Debug)]
pub(super) struct Slot<'a> {
    pub var: &'a compiled::Var,
    pub value: OnceCell<Value>,
}

impl<'a> Scope<'a> {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn with(payloads: &'a HashMap<String, Value>) -> Self {
        Self {
            values: Cow::Borrowed(payloads),
            ..Self::default()
        }
    }

    pub(crate) fn with_calls(mut self, calls: &'a Calls) -> Self {
        self.calls = Some(calls);
        self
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
        self.node(&path.root)
            .map_or(Ok(Value::Null), |node| node.read(path))
    }

    pub(super) fn presence(&self, path: &Path) -> Presence {
        self.node(&path.root)
            .map_or(Presence::Missing, |node| node.presence(path))
    }
}
