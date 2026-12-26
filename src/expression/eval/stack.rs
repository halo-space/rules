use crate::Error;
use crate::expression::ast::{BinaryOp, Expr, UnaryOp};
use crate::expression::items::Items;
use crate::expression::operand::Operand;
use crate::expression::slots::Slot;

pub(super) enum Frame<'a, 'input> {
    Read(Slot<'a, 'input>, &'a Expr),
    Unary(UnaryOp),
    Left(BinaryOp, &'a Expr),
    Right(BinaryOp, Operand<'a, 'input>),
    Boolean,
    Items(Items<'a>, &'a [Expr]),
}

/// A scalar comparison only needs one pending operation at a time.
/// Longer expressions and variable chains still grow on the heap.
#[derive(Default)]
pub(super) struct Stack<'a, 'input> {
    first: Option<Frame<'a, 'input>>,
    rest: Vec<Frame<'a, 'input>>,
}

impl<'a, 'input> Stack<'a, 'input> {
    pub(super) fn push(&mut self, frame: Frame<'a, 'input>) {
        if self.first.is_none() {
            self.first = Some(frame);
        } else {
            self.rest.push(frame);
        }
    }

    pub(super) fn pop(&mut self) -> Option<Frame<'a, 'input>> {
        self.rest.pop().or_else(|| self.first.take())
    }

    pub(super) fn locate(&self, error: Error) -> Error {
        for frame in self.rest.iter().rev().chain(&self.first) {
            if let Frame::Read(slot, _) = frame {
                return error.with_path(slot.var.path.clone());
            }
        }
        error
    }
}
