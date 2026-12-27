use super::bounds::Bounds;
use super::function::Function;
use super::operand::Operand;
use super::{Budget, builtins};
use crate::{Error, size};

/// Charge in source order, keep evaluated inputs borrowed until consumption.
pub(super) struct Items<'a, 'input> {
    kind: Kind<'a>,
    bytes: size::Budget,
    held: usize,
    values: Vec<Operand<'a, 'input>>,
}

enum Kind<'a> {
    Array(Bounds),
    Call(&'a Function),
}

impl<'a, 'input: 'a> Items<'a, 'input> {
    pub(super) fn args(function: &'a Function, len: usize, max: usize) -> Result<Self, Error> {
        Self::new(
            Kind::Call(function),
            len,
            size::Budget::new("argument bytes", max),
        )
    }

    pub(super) fn array(len: usize, bounds: Bounds) -> Result<Self, Error> {
        Self::new(Kind::Array(bounds), len, bounds.array()?)
    }

    fn new(kind: Kind<'a>, len: usize, mut bytes: size::Budget) -> Result<Self, Error> {
        bytes.array(len)?;
        Ok(Self {
            kind,
            bytes,
            held: 0,
            // Later operands can suspend this group for an entire variable chain.
            values: Vec::with_capacity(len.min(4)),
        })
    }

    pub(super) fn held(&self) -> usize {
        self.held
    }

    pub(super) fn push(&mut self, value: Operand<'a, 'input>) -> Result<(), Error> {
        if let Kind::Array(bounds) = self.kind {
            value.nested(bounds.depth, 1)?;
        }
        let before = self.bytes.used();
        self.bytes.charge(&value)?;
        // Owned parts are a subset of the checked compact bytes.
        self.held += value.held(self.bytes.used() - before);
        self.values.push(value);
        Ok(())
    }

    pub(super) fn finish(self, budget: &Budget) -> Result<Operand<'a, 'input>, Error> {
        let result = match self.kind {
            Kind::Array(_) => {
                let framing = 2 + self.values.len().saturating_sub(1);
                return Ok(Operand::Array {
                    items: self.values,
                    held: self.held + framing,
                });
            }
            Kind::Call(Function::Builtin(f)) => {
                return builtins::call(*f, &self.values, budget.values);
            }
            Kind::Call(Function::Custom(f)) => {
                budget.call(f, self.values.into_iter().map(Operand::into_owned))?
            }
        };
        budget.values.checked(result).map(Operand::Owned)
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Function, Items, Operand};
    use crate::expression::ast::Builtin;
    use serde_json::json;

    #[test]
    fn builtin_keeps_both_references_and_charges_both() -> Result<(), Error> {
        let function = Function::Builtin(Builtin::ListContains);
        let list = &json!([1, 2]);
        let bytes = b"[[1,2],[1,2]]".len();
        let mut items = Items::args(&function, 2, bytes)?;
        items.push(Operand::Input(list))?;
        items.push(Operand::Local(list))?;
        assert_eq!(items.bytes.used(), bytes);
        assert_eq!(items.held(), 0);
        let [Operand::Input(input), Operand::Local(local)] = items.values.as_slice() else {
            panic!("both arguments must stay borrowed");
        };
        assert!(std::ptr::eq(*input, list));
        assert!(std::ptr::eq(*local, list));
        Ok(())
    }
}
