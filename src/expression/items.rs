use serde_json::Value;

use super::ast::Builtin;
use super::bounds::Bounds;
use super::function::{Custom, Function};
use super::operand::Operand;
use super::{Budget, builtins};
use crate::{Error, size};

/// Reserve brackets and separators before the first expression is evaluated.
pub(super) struct Items<'a> {
    kind: Kind<'a>,
    bytes: size::Budget,
}

enum Kind<'a> {
    Array(Bounds, Vec<Value>),
    Custom(&'a Custom, Vec<Value>),
    // Input and local references only need to live until this call returns.
    Builtin(Builtin, Vec<Operand<'a, 'a>>),
}

impl<'a> Items<'a> {
    pub(super) fn args(function: &'a Function, len: usize, max: usize) -> Result<Self, Error> {
        let mut bytes = size::Budget::new("argument bytes", max);
        bytes.array(len)?;
        let kind = match function {
            Function::Builtin(f) => Kind::Builtin(*f, Vec::with_capacity(len)),
            Function::Custom(f) => Kind::Custom(f, Vec::with_capacity(len)),
        };
        Ok(Self { kind, bytes })
    }

    pub(super) fn array(len: usize, bounds: Bounds) -> Result<Self, Error> {
        let mut bytes = bounds.array()?;
        bytes.array(len)?;
        Ok(Self {
            kind: Kind::Array(bounds, Vec::with_capacity(len)),
            bytes,
        })
    }

    pub(super) fn push(&mut self, value: Operand<'a, 'a>) -> Result<(), Error> {
        if let Kind::Array(bounds, _) = self.kind {
            bounds.child(&value)?;
        }
        self.bytes.charge(&*value)?;
        match &mut self.kind {
            Kind::Builtin(_, args) => args.push(value),
            Kind::Array(_, values) | Kind::Custom(_, values) => values.push(value.into_owned()),
        }
        Ok(())
    }

    pub(super) fn finish(self, budget: &Budget) -> Result<Value, Error> {
        let result = match self.kind {
            Kind::Array(_, values) => return Ok(Value::Array(values)),
            Kind::Builtin(f, args) => builtins::call(f, &args)?,
            Kind::Custom(f, args) => budget.call(f, &args)?,
        };
        budget.values.checked(result)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Builtin, Error, Function, Items, Kind, Operand};

    #[test]
    fn builtin_keeps_both_references_and_charges_both() -> Result<(), Error> {
        let function = Function::Builtin(Builtin::ListContains);
        let list = &json!([1, 2]);
        let bytes = b"[[1,2],[1,2]]".len();
        let mut items = Items::args(&function, 2, bytes)?;
        items.push(Operand::Input(list))?;
        items.push(Operand::Local(list))?;
        assert_eq!(items.bytes.used(), bytes);
        let Kind::Builtin(_, args) = items.kind else {
            panic!("expected builtin arguments");
        };
        let [Operand::Input(input), Operand::Local(local)] = args.as_slice() else {
            panic!("both arguments must stay borrowed");
        };
        assert!(std::ptr::eq(*input, list));
        assert!(std::ptr::eq(*local, list));
        Ok(())
    }
}
