use std::collections::HashMap;

use super::{Fact, FactHandle, Lookup, Memory, Row};

/// Resolve the source facts once per prefix. No encoded key survives a read.
#[derive(Default)]
pub(super) struct Probe<'a> {
    facts: Vec<&'a Fact>,
    columns: Vec<usize>,
    row: Vec<(&'a str, FactHandle)>,
}

impl<'a> Probe<'a> {
    pub(super) fn bind(
        &mut self,
        prefix: &Row<'a>,
        fields: &[Lookup],
        memory: &'a Memory,
    ) -> Option<&[&'a Fact]> {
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
        self.facts.clear();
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
            self.facts.push(memory.fact(handle)?);
        }
        Some(&self.facts)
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
