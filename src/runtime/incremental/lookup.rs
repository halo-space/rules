use std::collections::HashMap;

use serde_json::Value;

use crate::Fact;
use crate::expression::{NumberKey, number_key};
use crate::model::compiled::Lookup;

use super::super::memory::{FactHandle, Slots};
use super::layout::Path;

#[derive(Debug)]
pub(super) struct LookupIndex {
    descriptors: Vec<Lookup>,
    state: State,
}

#[derive(Debug)]
pub(super) enum LookupSlot {
    Ready(LookupIndex),
    Disabled,
}

#[derive(Debug)]
pub(super) enum LookupChange {
    None,
    #[cfg(any(test, feature = "internal-bench"))]
    Insert {
        key: Key,
        handle: FactHandle,
        was_empty: bool,
    },
    Remove {
        key: Key,
        handle: FactHandle,
    },
    Replace {
        old_key: Key,
        new_key: Key,
        handle: FactHandle,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LookupError {
    Unsupported,
    Invariant,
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
        memory: &Slots,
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
        memory: &Slots,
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

    #[cfg(any(test, feature = "internal-bench"))]
    pub(super) fn insert(
        &mut self,
        handle: FactHandle,
        fact: &Fact,
    ) -> Result<LookupChange, LookupError> {
        let Some(key) = candidate_key(fact, &self.descriptors) else {
            return Err(LookupError::Unsupported);
        };
        match &mut self.state {
            State::Empty => {
                let shape = key.shape();
                let mut buckets = HashMap::new();
                insert_bucket(&mut buckets, key.clone(), handle)?;
                self.state = State::Ready { shape, buckets };
                Ok(LookupChange::Insert {
                    key,
                    handle,
                    was_empty: true,
                })
            }
            State::Ready { shape, buckets } => {
                if !key.matches_shape(shape) {
                    return Err(LookupError::Unsupported);
                }
                insert_bucket(buckets, key.clone(), handle)?;
                Ok(LookupChange::Insert {
                    key,
                    handle,
                    was_empty: false,
                })
            }
        }
    }

    pub(super) fn remove(
        &mut self,
        handle: FactHandle,
        fact: &Fact,
    ) -> Result<LookupChange, LookupError> {
        let Some(key) = candidate_key(fact, &self.descriptors) else {
            return Err(LookupError::Unsupported);
        };
        let State::Ready { shape, buckets } = &mut self.state else {
            return Err(LookupError::Invariant);
        };
        if !key.matches_shape(shape) || !remove_bucket(buckets, &key, handle) {
            return Err(LookupError::Invariant);
        }
        Ok(LookupChange::Remove { key, handle })
    }

    pub(super) fn replace(
        &mut self,
        handle: FactHandle,
        old_fact: &Fact,
        new_fact: &Fact,
    ) -> Result<LookupChange, LookupError> {
        let Some(old_key) = candidate_key(old_fact, &self.descriptors) else {
            return Err(LookupError::Unsupported);
        };
        let Some(new_key) = candidate_key(new_fact, &self.descriptors) else {
            return Err(LookupError::Unsupported);
        };
        if old_key == new_key {
            return Ok(LookupChange::None);
        }
        let State::Ready { shape, buckets } = &mut self.state else {
            return Err(LookupError::Invariant);
        };
        if !old_key.matches_shape(shape) || !new_key.matches_shape(shape) {
            return Err(LookupError::Unsupported);
        }
        if !remove_bucket(buckets, &old_key, handle) {
            return Err(LookupError::Invariant);
        }
        if let Err(error) = insert_bucket(buckets, new_key.clone(), handle) {
            let _ = insert_bucket(buckets, old_key.clone(), handle);
            return Err(error);
        }
        Ok(LookupChange::Replace {
            old_key,
            new_key,
            handle,
        })
    }

    pub(super) fn undo(&mut self, change: LookupChange) -> Result<(), LookupError> {
        match change {
            LookupChange::None => Ok(()),
            #[cfg(any(test, feature = "internal-bench"))]
            LookupChange::Insert {
                key,
                handle,
                was_empty,
            } => {
                let State::Ready { buckets, .. } = &mut self.state else {
                    return Err(LookupError::Invariant);
                };
                if !remove_bucket(buckets, &key, handle) {
                    return Err(LookupError::Invariant);
                }
                if was_empty && buckets.is_empty() {
                    self.state = State::Empty;
                }
                Ok(())
            }
            LookupChange::Remove { key, handle } => {
                let State::Ready { buckets, .. } = &mut self.state else {
                    return Err(LookupError::Invariant);
                };
                insert_bucket(buckets, key, handle)
            }
            LookupChange::Replace {
                old_key,
                new_key,
                handle,
            } => {
                let State::Ready { buckets, .. } = &mut self.state else {
                    return Err(LookupError::Invariant);
                };
                if !remove_bucket(buckets, &new_key, handle) {
                    return Err(LookupError::Invariant);
                }
                insert_bucket(buckets, old_key, handle)
            }
        }
    }
}

fn insert_bucket(
    buckets: &mut HashMap<Key, Vec<FactHandle>>,
    key: Key,
    handle: FactHandle,
) -> Result<(), LookupError> {
    let bucket = buckets.entry(key).or_default();
    let Err(position) = bucket.binary_search(&handle) else {
        return Err(LookupError::Invariant);
    };
    bucket.insert(position, handle);
    Ok(())
}

fn remove_bucket(
    buckets: &mut HashMap<Key, Vec<FactHandle>>,
    key: &Key,
    handle: FactHandle,
) -> bool {
    let Some(bucket) = buckets.get_mut(key) else {
        return false;
    };
    let Ok(position) = bucket.binary_search(&handle) else {
        return false;
    };
    bucket.remove(position);
    if bucket.is_empty() {
        buckets.remove(key);
    }
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Key {
    Scalar(Atom),
    Composite(Vec<Atom>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Shape {
    Scalar(Kind),
    Composite(Vec<Kind>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    String,
    Bool,
    Number,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Atom {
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
    memory: &Slots,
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
    memory: &Slots,
    descriptor: &Lookup,
) -> Option<Atom> {
    let mut offset = 0;
    for stage in &path.patterns[..pattern_index] {
        if stage.mode == crate::model::Mode::One {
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
