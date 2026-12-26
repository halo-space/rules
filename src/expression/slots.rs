use std::borrow::Cow;
use std::cell::{Cell, OnceCell};

use serde_json::Value;

use crate::model::compiled;

/// Each candidate or action has its own lazy results. An entry may borrow
/// immutable input data, but never a value owned by another entry.
#[derive(Debug)]
pub(super) struct Slots<'a> {
    vars: &'a compiled::Vars,
    values: Box<[Entry<'a>]>,
    used: Cell<usize>,
}

/// The two columns share one allocation. `value` is indexed by source,
/// while the first `used` entries of `order` record sources in write order.
#[derive(Debug, Default)]
struct Entry<'a> {
    value: OnceCell<Cow<'a, Value>>,
    order: Cell<usize>,
}

/// An unevaluated source held by the evaluator until its expression succeeds.
pub(super) struct Slot<'eval, 'input> {
    pub(super) var: &'input compiled::Var,
    slots: &'eval Slots<'input>,
    index: usize,
}

impl<'eval, 'input> Slot<'eval, 'input> {
    #[inline]
    pub(super) fn store(self, value: Cow<'input, Value>) -> &'eval Value {
        let slots = self.slots;
        slots.values[self.index].value.get_or_init(|| {
            let pos = slots.used.get();
            slots.values[pos].order.set(self.index);
            slots.used.set(pos + 1);
            value
        })
    }
}

impl<'a> Slots<'a> {
    pub(super) fn new(vars: &'a compiled::Vars) -> Self {
        Self {
            vars,
            values: (0..vars.slots()).map(|_| Entry::default()).collect(),
            used: Cell::new(0),
        }
    }

    #[inline]
    pub(super) fn pending(&self, name: &str) -> Option<Slot<'_, 'a>> {
        let index = self.vars.index(name)?;
        if self.values[index].value.get().is_some() {
            return None;
        }
        Some(Slot {
            var: self.vars.source(index),
            slots: self,
            index,
        })
    }

    pub(super) fn get(&self, name: &str) -> Option<&Cow<'a, Value>> {
        self.values[self.vars.index(name)?].value.get()
    }

    pub(super) fn clear(&mut self) {
        let used = self.used.take();
        if used == 0 {
            return;
        }
        if used == self.values.len() {
            self.values.fill_with(Entry::default);
            return;
        }
        // Only erase the value. Its entry may hold an index still needed below.
        for pos in 0..used {
            let index = self.values[pos].order.get();
            self.values[index].value = OnceCell::new();
        }
    }
}

#[cfg(test)]
mod cost;
#[cfg(test)]
mod tests;
