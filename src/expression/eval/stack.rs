use crate::expression::ast::{BinaryOp, Expr, UnaryOp};
use crate::expression::items::Items;
use crate::expression::operand::Operand;
use crate::expression::slots::Slot;
use crate::{Error, size};

pub(super) enum Frame<'a, 'input> {
    Read(Slot<'a, 'input>, &'a Expr),
    Unary(UnaryOp),
    Left(BinaryOp, &'a Expr),
    Right(BinaryOp, Operand<'a, 'input>),
    Boolean,
    Items(Items<'a, 'input>, &'a [Expr]),
}

/// Each frame remembers the total through this depth. Popping restores
/// the previous total, even when a partial group is immediately suspended again.
struct Entry<'a, 'input> {
    frame: Frame<'a, 'input>,
    bytes: usize,
}

/// A scalar comparison only needs one pending operation at a time.
/// Longer expressions and variable chains still grow on the heap.
pub(super) struct Stack<'a, 'input> {
    max: usize,
    first: Option<Entry<'a, 'input>>,
    rest: Vec<Entry<'a, 'input>>,
}

impl<'a, 'input: 'a> Stack<'a, 'input> {
    pub(super) fn new(max: usize) -> Self {
        Self {
            max,
            first: None,
            rest: Vec::new(),
        }
    }

    fn total(&self, frame: &Frame<'a, 'input>) -> Result<usize, Error> {
        if self.max == usize::MAX {
            return Ok(0);
        }
        let previous = self
            .rest
            .last()
            .or(self.first.as_ref())
            .map_or(0, |e| e.bytes);
        let mut bytes = size::Budget::new("pending bytes", self.max);
        bytes.reserve(previous)?;
        match frame {
            Frame::Right(_, left) => left.reserve(&mut bytes)?,
            Frame::Items(group, _) => bytes.reserve(group.held())?,
            Frame::Read(..) | Frame::Unary(_) | Frame::Left(..) | Frame::Boolean => {}
        }
        Ok(bytes.used())
    }

    pub(super) fn push(&mut self, frame: Frame<'a, 'input>) -> Result<(), Error> {
        let entry = Entry {
            bytes: self.total(&frame)?,
            frame,
        };
        if self.first.is_none() {
            self.first = Some(entry);
        } else {
            self.rest.push(entry);
        }
        Ok(())
    }

    pub(super) fn pop(&mut self) -> Option<Frame<'a, 'input>> {
        self.rest
            .pop()
            .or_else(|| self.first.take())
            .map(|e| e.frame)
    }

    pub(super) fn locate(&self, error: Error) -> Error {
        // A failed store already points at the read frame we just popped.
        if error.path().is_some() {
            return error;
        }
        for entry in self.rest.iter().rev().chain(&self.first) {
            if let Frame::Read(slot, _) = &entry.frame {
                return error.with_path(slot.var.path.clone());
            }
        }
        error
    }
}
