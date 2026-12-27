//! Pair corresponding fields in decoded key order without reordering the input.
use serde_json::{Map, Value, map};

type Object = Map<String, Value>;

pub(super) enum Fields<'a> {
    Left(map::Iter<'a>, &'a Object),
    Right(&'a Object, map::Iter<'a>),
    Sorted {
        left: &'a Object,
        right: &'a Object,
        start: usize,
    },
}

impl<'a> Fields<'a> {
    /// A different key set ends the comparison before any child is read.
    pub(super) fn pair(
        left: &'a Object,
        right: &'a Object,
        keys: &mut Vec<&'a String>,
    ) -> Option<Self> {
        if left.len() != right.len() {
            return None;
        }
        // Aligned keys prove the same shape in one linear pass.
        let aligned = left.keys().eq(right.keys());
        if !aligned && left.keys().any(|key| !right.contains_key(key)) {
            return None;
        }
        if left.len() <= 1 || left.keys().is_sorted() {
            return Some(Self::Left(left.iter(), right));
        }
        if !aligned && right.keys().is_sorted() {
            return Some(Self::Right(left, right.iter()));
        }

        // Nested objects append their own keys. Pop the smallest key first.
        let start = keys.len();
        keys.extend(left.keys());
        keys[start..].sort_unstable_by(|a, b| b.cmp(a));
        Some(Self::Sorted { left, right, start })
    }

    pub(super) fn next(&mut self, keys: &mut Vec<&'a String>) -> Option<(&'a Value, &'a Value)> {
        match self {
            Self::Left(fields, right) => fields.next().map(|(key, value)| (value, &right[key])),
            Self::Right(left, fields) => fields.next().map(|(key, value)| (&left[key], value)),
            Self::Sorted { left, right, start } => {
                if keys.len() == *start {
                    return None;
                }
                keys.pop().map(|key| (&left[key], &right[key]))
            }
        }
    }
}
