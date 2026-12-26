use std::collections::HashMap;

use serde_json::Value;

use crate::Error;
use crate::Fact;
use crate::expression::{NumberKey, number_key};
use crate::model::compiled::Lookup;

use super::budget::Budget;
use crate::runtime::hit::Bindings;
use crate::runtime::memory::{FactHandle, Memory};

pub(super) struct Index<'a> {
    descriptors: &'a [Lookup],
    state: LookupState,
}

enum LookupState {
    Empty,
    Ready {
        shape: KeyShape,
        buckets: HashMap<JoinKey, Vec<FactHandle>>,
    },
}

impl<'a> Index<'a> {
    pub(super) fn build(
        descriptors: &'a [Lookup],
        candidate_handles: &[FactHandle],
        memory: &Memory,
        budget: &mut Budget,
    ) -> Result<Option<Self>, Error> {
        if descriptors.is_empty() {
            return Ok(None);
        }

        let Some((first_handle, remaining_handles)) = candidate_handles.split_first() else {
            return Ok(Some(Self {
                descriptors,
                state: LookupState::Empty,
            }));
        };

        budget.visit_candidate()?;
        let Some(first_fact) = memory.fact(*first_handle) else {
            return Ok(None);
        };
        let Some(first_key) = candidate_key(first_fact, descriptors) else {
            return Ok(None);
        };
        let shape = first_key.shape();
        let mut buckets: HashMap<JoinKey, Vec<FactHandle>> = HashMap::new();
        buckets.entry(first_key).or_default().push(*first_handle);

        for handle in remaining_handles {
            budget.visit_candidate()?;
            let Some(fact) = memory.fact(*handle) else {
                return Ok(None);
            };
            let Some(key) = candidate_key(fact, descriptors) else {
                return Ok(None);
            };
            if !key.matches_shape(&shape) {
                return Ok(None);
            }
            buckets.entry(key).or_default().push(*handle);
        }

        Ok(Some(Self {
            descriptors,
            state: LookupState::Ready { shape, buckets },
        }))
    }

    pub(super) fn candidates<'b>(
        &'b self,
        bindings: &Bindings<'_>,
        memory: &Memory,
    ) -> Option<&'b [FactHandle]> {
        match &self.state {
            LookupState::Empty => Some(&[]),
            LookupState::Ready { shape, buckets } => {
                let key = binding_key(bindings, memory, self.descriptors)?;
                if !key.matches_shape(shape) {
                    return None;
                }

                Some(buckets.get(&key).map(Vec::as_slice).unwrap_or_default())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum JoinKey {
    Scalar(Key),
    Composite(Vec<Key>),
}

impl JoinKey {
    fn shape(&self) -> KeyShape {
        match self {
            Self::Scalar(key) => KeyShape::Scalar(key.kind()),
            Self::Composite(keys) => KeyShape::Composite(keys.iter().map(Key::kind).collect()),
        }
    }

    fn matches_shape(&self, shape: &KeyShape) -> bool {
        match (self, shape) {
            (Self::Scalar(key), KeyShape::Scalar(kind)) => key.kind() == *kind,
            (Self::Composite(keys), KeyShape::Composite(kinds)) => {
                keys.len() == kinds.len()
                    && keys
                        .iter()
                        .zip(kinds)
                        .all(|(key, kind)| key.kind() == *kind)
            }
            (Self::Scalar(_), KeyShape::Composite(_))
            | (Self::Composite(_), KeyShape::Scalar(_)) => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum KeyShape {
    Scalar(KeyKind),
    Composite(Vec<KeyKind>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyKind {
    String,
    Bool,
    Number,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    String(String),
    Bool(bool),
    Number(NumberKey),
}

impl Key {
    const fn kind(&self) -> KeyKind {
        match self {
            Self::String(_) => KeyKind::String,
            Self::Bool(_) => KeyKind::Bool,
            Self::Number(_) => KeyKind::Number,
        }
    }
}

fn candidate_key(fact: &Fact, descriptors: &[Lookup]) -> Option<JoinKey> {
    match descriptors {
        [] => None,
        [descriptor] => fact_key(fact, &descriptor.current).map(JoinKey::Scalar),
        descriptors => descriptors
            .iter()
            .map(|descriptor| fact_key(fact, &descriptor.current))
            .collect::<Option<Vec<_>>>()
            .map(JoinKey::Composite),
    }
}

fn binding_key(
    bindings: &Bindings<'_>,
    memory: &Memory,
    descriptors: &[Lookup],
) -> Option<JoinKey> {
    match descriptors {
        [] => None,
        [descriptor] => previous_key(bindings, memory, descriptor).map(JoinKey::Scalar),
        descriptors => descriptors
            .iter()
            .map(|descriptor| previous_key(bindings, memory, descriptor))
            .collect::<Option<Vec<_>>>()
            .map(JoinKey::Composite),
    }
}

fn previous_key(bindings: &Bindings<'_>, memory: &Memory, descriptor: &Lookup) -> Option<Key> {
    let handle = bindings.get(&descriptor.binding)?;
    let fact = memory.fact(handle)?;
    fact_key(fact, &descriptor.previous)
}

fn fact_key(fact: &Fact, fields: &[String]) -> Option<Key> {
    let (field, remaining) = fields.split_first()?;
    match field.as_str() {
        "id" if remaining.is_empty() => Some(Key::String(fact.id.clone())),
        "type" if remaining.is_empty() => Some(Key::String(fact.fact_type.clone())),
        "id" | "type" => None,
        "data" => value_key(&fact.data, remaining),
        field => {
            let Value::Object(data) = &fact.data else {
                return None;
            };
            value_key(data.get(field)?, remaining)
        }
    }
}

fn value_key(value: &Value, fields: &[String]) -> Option<Key> {
    let mut current = value;
    for field in fields {
        let Value::Object(object) = current else {
            return None;
        };
        current = object.get(field)?;
    }

    match current {
        Value::String(value) => Some(Key::String(value.clone())),
        Value::Bool(value) => Some(Key::Bool(*value)),
        Value::Number(value) => number_key(value).map(Key::Number),
        _ => None,
    }
}
