use std::collections::HashMap;

use serde_json::Value;

use crate::expression::{NumberKey, number_key};
use crate::model::{Fact, compiled::Lookup};

use super::super::memory::{FactHandle, Memory};
use super::layout::Path;

#[derive(Debug)]
pub(super) struct LookupIndex {
    descriptors: Vec<Lookup>,
    state: State,
}

#[derive(Debug)]
enum State {
    Empty,
    Ready {
        shape: Shape,
        buckets: HashMap<Key, Vec<FactHandle>>,
    },
}

impl LookupIndex {
    pub(super) fn build(
        path: &Path,
        pattern_index: usize,
        candidate_handles: &[FactHandle],
        memory: &Memory,
    ) -> Option<Self> {
        let descriptors = path.patterns[pattern_index]
            .condition
            .as_ref()?
            .lookups
            .clone();
        if descriptors.is_empty() {
            return None;
        }
        let mut buckets = HashMap::new();
        let Some((first, rest)) = candidate_handles.split_first() else {
            return Some(Self {
                descriptors,
                state: State::Empty,
            });
        };
        let key = candidate_key(memory.fact(*first)?, &descriptors)?;
        let shape = key.shape();
        buckets.entry(key).or_insert_with(Vec::new).push(*first);
        for handle in rest {
            let key = candidate_key(memory.fact(*handle)?, &descriptors)?;
            if !key.matches_shape(&shape) {
                return None;
            }
            buckets.entry(key).or_insert_with(Vec::new).push(*handle);
        }
        Some(Self {
            descriptors,
            state: State::Ready { shape, buckets },
        })
    }

    pub(super) fn candidates(
        &self,
        path: &Path,
        pattern_index: usize,
        prefix: &[FactHandle],
        memory: &Memory,
    ) -> Option<&[FactHandle]> {
        match &self.state {
            State::Empty => Some(&[]),
            State::Ready { shape, buckets } => {
                let key = binding_key(path, pattern_index, prefix, memory, &self.descriptors)?;
                if !key.matches_shape(shape) {
                    return None;
                }
                Some(buckets.get(&key).map(Vec::as_slice).unwrap_or_default())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    Scalar(Atom),
    Composite(Vec<Atom>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Shape {
    Scalar(Kind),
    Composite(Vec<Kind>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    String,
    Bool,
    Number,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Atom {
    String(String),
    Bool(bool),
    Number(NumberKey),
}

impl Key {
    fn shape(&self) -> Shape {
        match self {
            Self::Scalar(atom) => Shape::Scalar(atom.kind()),
            Self::Composite(atoms) => Shape::Composite(atoms.iter().map(Atom::kind).collect()),
        }
    }

    fn matches_shape(&self, shape: &Shape) -> bool {
        match (self, shape) {
            (Self::Scalar(atom), Shape::Scalar(kind)) => atom.kind() == *kind,
            (Self::Composite(atoms), Shape::Composite(kinds)) => {
                atoms.len() == kinds.len()
                    && atoms
                        .iter()
                        .zip(kinds)
                        .all(|(atom, kind)| atom.kind() == *kind)
            }
            _ => false,
        }
    }
}

impl Atom {
    const fn kind(&self) -> Kind {
        match self {
            Self::String(_) => Kind::String,
            Self::Bool(_) => Kind::Bool,
            Self::Number(_) => Kind::Number,
        }
    }
}

fn candidate_key(fact: &Fact, descriptors: &[Lookup]) -> Option<Key> {
    match descriptors {
        [descriptor] => fact_key(fact, &descriptor.current).map(Key::Scalar),
        [_, ..] => descriptors
            .iter()
            .map(|descriptor| fact_key(fact, &descriptor.current))
            .collect::<Option<Vec<_>>>()
            .map(Key::Composite),
        [] => None,
    }
}

fn binding_key(
    path: &Path,
    pattern_index: usize,
    prefix: &[FactHandle],
    memory: &Memory,
    descriptors: &[Lookup],
) -> Option<Key> {
    match descriptors {
        [descriptor] => {
            previous_key(path, pattern_index, prefix, memory, descriptor).map(Key::Scalar)
        }
        [_, ..] => descriptors
            .iter()
            .map(|descriptor| previous_key(path, pattern_index, prefix, memory, descriptor))
            .collect::<Option<Vec<_>>>()
            .map(Key::Composite),
        [] => None,
    }
}

fn previous_key(
    path: &Path,
    pattern_index: usize,
    prefix: &[FactHandle],
    memory: &Memory,
    descriptor: &Lookup,
) -> Option<Atom> {
    let mut offset = 0;
    for stage in &path.patterns[..pattern_index] {
        if stage.cardinality == crate::model::Cardinality::One {
            let handle = if stage.binding == descriptor.binding {
                prefix.get(offset).copied()?
            } else {
                offset += 1;
                continue;
            };
            return fact_key(memory.fact(handle)?, &descriptor.previous);
        }
    }
    None
}

fn fact_key(fact: &Fact, fields: &[String]) -> Option<Atom> {
    let (field, remaining) = fields.split_first()?;
    match field.as_str() {
        "id" if remaining.is_empty() => Some(Atom::String(fact.id.clone())),
        "type" if remaining.is_empty() => Some(Atom::String(fact.fact_type.clone())),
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

fn value_key(value: &Value, fields: &[String]) -> Option<Atom> {
    let mut current = value;
    for field in fields {
        let Value::Object(object) = current else {
            return None;
        };
        current = object.get(field)?;
    }
    match current {
        Value::String(value) => Some(Atom::String(value.clone())),
        Value::Bool(value) => Some(Atom::Bool(*value)),
        Value::Number(value) => number_key(value).map(Atom::Number),
        _ => None,
    }
}
