use crate::expression::Budget;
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

// Only the top frame may still need an exact measurement.
enum Usage {
    Exact(usize),
    Deferred { previous: usize },
}

struct Entry<'a, 'input> {
    frame: Frame<'a, 'input>,
    usage: Usage,
}

/// A scalar comparison only needs one pending operation at a time.
/// Longer expressions and variable chains still grow on the heap.
pub(super) struct Stack<'a, 'input> {
    max: usize,
    single: usize,
    first: Option<Entry<'a, 'input>>,
    rest: Vec<Entry<'a, 'input>>,
}

impl<'a, 'input: 'a> Stack<'a, 'input> {
    pub(super) fn new(budget: &Budget) -> Self {
        Self {
            max: budget.pending,
            single: budget.values.bytes.maximum(),
            first: None,
            rest: Vec::new(),
        }
    }

    fn usage(&mut self, frame: &Frame<'a, 'input>) -> Result<Usage, Error> {
        if self.max == usize::MAX {
            return Ok(Usage::Exact(0));
        }
        let mut bytes = size::Budget::new("pending bytes", self.max);
        if let Some(top) = self.rest.last_mut().or(self.first.as_mut()) {
            match top.usage {
                Usage::Exact(total) => bytes.reserve(total)?,
                Usage::Deferred { previous } => {
                    bytes.reserve(previous)?;
                    top.frame.charge(&mut bytes)?;
                    top.usage = Usage::Exact(bytes.used());
                }
            }
        }
        // Every owned result already passed its single-value check. If even
        // that upper bound fits, a direct right operand needs no second scan.
        if matches!(frame, Frame::Right(_, Operand::Owned(_))) && bytes.fits(self.single) {
            return Ok(Usage::Deferred {
                previous: bytes.used(),
            });
        }
        frame.charge(&mut bytes)?;
        Ok(Usage::Exact(bytes.used()))
    }

    pub(super) fn push(&mut self, frame: Frame<'a, 'input>) -> Result<(), Error> {
        let entry = Entry {
            usage: self.usage(&frame)?,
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

impl Frame<'_, '_> {
    fn charge(&self, bytes: &mut size::Budget) -> Result<(), Error> {
        match self {
            Self::Right(_, left) => left.reserve(bytes),
            Self::Items(group, _) => bytes.reserve(group.held()),
            Self::Read(..) | Self::Unary(_) | Self::Left(..) | Self::Boolean => Ok(()),
        }
    }
}
