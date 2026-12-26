use std::borrow::Cow;

use serde_json::Value;

use crate::Error;
use crate::expression::ast::{BinaryOp, Expr, UnaryOp};
use crate::expression::items::Items;
use crate::expression::scope::Slot;

pub(super) enum Frame<'a> {
    Read(&'a Slot<'a>, &'a Expr),
    Unary(UnaryOp),
    Left(BinaryOp, &'a Expr),
    Right(BinaryOp, Cow<'a, Value>),
    Boolean,
    Items(Items<'a>, &'a [Expr]),
}

/// A scalar comparison only needs one pending operation at a time.
/// Longer expressions and variable chains still grow on the heap.
#[derive(Default)]
pub(super) struct Stack<'a> {
    first: Option<Frame<'a>>,
    rest: Vec<Frame<'a>>,
}

impl<'a> Stack<'a> {
    pub(super) fn push(&mut self, frame: Frame<'a>) {
        if self.first.is_none() {
            self.first = Some(frame);
        } else {
            self.rest.push(frame);
        }
    }

    pub(super) fn pop(&mut self) -> Option<Frame<'a>> {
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
