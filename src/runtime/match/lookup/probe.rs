use std::collections::HashMap;

use super::{Bounds, FactHandle, Key, Lookup, Memory, Parts, Row};

/// Scratch storage belongs to one index. Only column positions survive a row change.
pub(super) struct Probe<'a> {
    key: Parts<Key<'a>>,
    columns: Vec<usize>,
    row: Vec<(&'a str, FactHandle)>,
}

impl<'a> Probe<'a> {
    pub(super) const fn new() -> Self {
        Self {
            key: Parts::Many(Vec::new()),
            columns: Vec::new(),
            row: Vec::new(),
        }
    }

    pub(super) fn read(
        &mut self,
        prefix: &Row<'a>,
        fields: &[Lookup],
        memory: &'a Memory,
        bounds: Bounds,
    ) -> Option<&Parts<Key<'a>>> {
        let read =
            |field: &Lookup, handle| Key::read(memory.fact(handle)?, &field.previous, bounds);
        if let [field] = fields {
            self.key = Parts::One(read(field, prefix.get(&field.binding)?)?);
            return Some(&self.key);
        }

        // Every prefix in this stage has the same names in the same order.
        // Find their positions once, then walk each wide row only once.
        if prefix.len() > 1 {
            self.row.clear();
            self.row.reserve(prefix.len());
            self.row.extend(prefix.iter());
            if self.columns.is_empty() {
                self.columns = columns(&self.row, fields)?;
            }
        }
        let Parts::Many(keys) = &mut self.key else {
            unreachable!("the field count is fixed for an index")
        };
        keys.clear();
        for (i, field) in fields.iter().enumerate() {
            let handle = if prefix.len() > 1 {
                let &(name, handle) = self.row.get(self.columns[i])?;
                if name != field.binding {
                    return None;
                }
                handle
            } else {
                prefix.get(&field.binding)?
            };
            keys.push(read(field, handle)?);
        }
        Some(&self.key)
    }
}

fn columns(row: &[(&str, FactHandle)], fields: &[Lookup]) -> Option<Vec<usize>> {
    let positions: HashMap<_, _> = row
        .iter()
        .enumerate()
        .map(|(i, &(name, _))| (name, i))
        .collect();
    fields
        .iter()
        .map(|field| positions.get(field.binding.as_str()).copied())
        .collect()
}
