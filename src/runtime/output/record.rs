use serde::Serialize;
use serde_json::{Map, Value};

use crate::expression::Operand;
use crate::runtime::bindings::Refs;
use crate::runtime::hit::Hit;
use crate::runtime::memory::Memory;
use crate::{Command, Error, Event, Matched, Update};

/// The borrowed wire shape of `Matched`. Resolve handles before charging any bytes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::runtime) struct Selection<'a> {
    rule_id: &'a str,
    bindings: Refs<'a>,
}

impl<'a> Selection<'a> {
    pub(in crate::runtime) fn new(hit: &Hit<'a>, memory: &'a Memory) -> Result<Self, Error> {
        Ok(Self {
            rule_id: &hit.rule.id,
            bindings: Refs::new(hit, memory)?,
        })
    }
}

impl From<Selection<'_>> for Matched {
    fn from(item: Selection<'_>) -> Self {
        Self {
            rule_id: item.rule_id.to_owned(),
            bindings: item.bindings.into(),
        }
    }
}

/// Serialize in Update field order while the source fact is still borrowed.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::runtime) struct Change<'a> {
    pub(in crate::runtime) fact_type: &'a str,
    pub(in crate::runtime) id: &'a str,
    pub(in crate::runtime) path: &'a str,
    pub(in crate::runtime) value: Operand<'a, 'a>,
}

impl From<Change<'_>> for Update {
    fn from(item: Change<'_>) -> Self {
        Self {
            fact_type: item.fact_type.to_owned(),
            id: item.id.to_owned(),
            path: item.path.to_owned(),
            value: item.value.into_owned(),
        }
    }
}

/// Match the public event's wire order. Only admitted records own names.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::runtime) struct Emit<'a> {
    rule_id: &'a str,
    name: &'a str,
    pub(in crate::runtime) payload: Value,
}

impl<'a> Emit<'a> {
    pub(super) fn new(name: &'a str, matched: &'a Matched) -> Self {
        Self {
            rule_id: &matched.rule_id,
            name,
            payload: Value::Object(Map::new()),
        }
    }
}

impl From<Emit<'_>> for Event {
    fn from(item: Emit<'_>) -> Self {
        Self {
            rule_id: item.rule_id.to_owned(),
            name: item.name.to_owned(),
            payload: item.payload,
        }
    }
}

/// Borrow only the identity of this hit. The command owns a separate map
/// once its complete wire representation has passed the byte check.
#[derive(Serialize)]
pub(in crate::runtime) struct Invoke<'a> {
    name: &'a str,
    pub(in crate::runtime) args: Value,
    #[serde(flatten)]
    matched: &'a Matched,
}

impl<'a> Invoke<'a> {
    pub(super) fn new(name: &'a str, matched: &'a Matched) -> Self {
        Self {
            name,
            args: Value::Object(Map::new()),
            matched,
        }
    }
}

impl From<Invoke<'_>> for Command {
    fn from(item: Invoke<'_>) -> Self {
        Self {
            name: item.name.to_owned(),
            args: item.args,
            rule_id: item.matched.rule_id.clone(),
            bindings: item.matched.bindings.clone(),
        }
    }
}
