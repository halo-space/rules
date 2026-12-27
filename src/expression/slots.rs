use std::borrow::Cow;
use std::cell::Cell;

use serde_json::Value;

use super::operand::Operand;
use crate::model::compiled;
use crate::{Error, size};

mod values;
use values::Values;

/// Each candidate or action has its own lazy results. An entry may borrow
/// immutable input data, but never a value owned by another entry.
#[derive(Debug)]
pub(super) struct Slots<'a> {
    vars: &'a compiled::Vars,
    values: Values<'a>,
    bytes: Cell<size::Budget>,
}

/// An unevaluated source held by the evaluator until its expression succeeds.
pub(super) struct Slot<'eval, 'input> {
    pub(super) var: &'input compiled::Var,
    slots: &'eval Slots<'input>,
    index: usize,
}

impl<'eval, 'input> Slot<'eval, 'input> {
    #[inline]
    pub(super) fn store(self, value: Operand<'_, 'input>) -> Result<&'eval Value, Error> {
        let slots = self.slots;
        if let Some(stored) = slots.values.get(self.index) {
            return Ok(stored);
        }
        // Local projections need a copy. Check it before retaining the value.
        if !matches!(value, Operand::Input(_)) {
            let mut bytes = slots.bytes.get();
            bytes
                .charge(&value)
                .map_err(|error| error.with_path(self.var.path.clone()))?;
            slots.bytes.set(bytes);
        }
        Ok(slots
            .values
            .insert(self.index, value.retain(), slots.vars.slots()))
    }
}

impl<'a> Slots<'a> {
    pub(super) fn new(vars: &'a compiled::Vars, maximum: usize) -> Self {
        Self {
            vars,
            values: Values::default(),
            bytes: Cell::new(size::Budget::new("variable bytes", maximum)),
        }
    }

    #[inline]
    pub(super) fn pending(&self, name: &str) -> Option<Slot<'_, 'a>> {
        let index = self.vars.index(name)?;
        if self.values.get(index).is_some() {
            return None;
        }
        Some(Slot {
            var: self.vars.source(index),
            slots: self,
            index,
        })
    }

    pub(super) fn get(&self, name: &str) -> Option<&Cow<'a, Value>> {
        self.values.get(self.vars.index(name)?)
    }

    pub(super) fn clear(&mut self) {
        if self.values.clear() {
            self.bytes.get_mut().clear();
        }
    }
}

#[cfg(test)]
mod cost;
#[cfg(test)]
mod tests;
