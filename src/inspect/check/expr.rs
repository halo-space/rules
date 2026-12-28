use super::{Hint, Kind, Scope, Shape, conflict};
use crate::Error;
use crate::expression::{BinaryOp, Builtin, Expr, Function, UnaryOp};

impl<'a> Scope<'a> {
    // Only a variable can expose a literal array to a later indexed path.
    // Store its item hints once. Aliases copy the slot, never the whole array.
    pub(super) fn variable(&mut self, expr: &Expr) -> Result<Hint<'a>, Error> {
        let Expr::Array(items) = expr else {
            return self.expr(expr);
        };
        let mut hints = Vec::with_capacity(items.len());
        let item = common(items, |expr| {
            let hint = self.variable(expr)?;
            hints.push(hint);
            Ok(hint.kind())
        })?;
        let slot = Some(self.lists.len());
        self.lists.push(hints);
        Ok(Hint::new(Shape::List { item, slot }))
    }

    pub(super) fn expr(&self, expr: &Expr) -> Result<Hint<'a>, Error> {
        match expr {
            Expr::Literal(value) => Ok(Hint::plain(Kind::of(value))),
            Expr::Path(path) => self.read(path),
            Expr::Array(items) => Ok(Hint::new(Shape::List {
                item: common(items, |expr| Ok(self.expr(expr)?.kind()))?,
                slot: None,
            })),
            Expr::Unary { op, expr } => {
                let kind = match op {
                    UnaryOp::Not => Kind::Bool,
                    UnaryOp::Neg => Kind::Number,
                };
                self.expect(expr, kind)?;
                Ok(Hint::plain(kind))
            }
            Expr::Binary { left, op, right } => self.binary(left, *op, right),
            Expr::Call { function, args } => self.call(function, args),
        }
    }

    pub(super) fn expect(&self, expr: &Expr, expected: Kind) -> Result<Hint<'a>, Error> {
        let hint = self.expr(expr)?;
        if hint.kind() != Kind::Unknown && hint.kind() != expected {
            return Err(mismatch(expr, expected.name(), hint.kind()));
        }
        Ok(hint)
    }

    fn binary(&self, left: &Expr, op: BinaryOp, right: &Expr) -> Result<Hint<'a>, Error> {
        use BinaryOp::{Add, And, Div, Eq, Gt, Gte, In, Lt, Lte, Mul, Ne, NotIn, Or, Rem, Sub};
        let result = match op {
            Add | Sub | Mul | Div | Rem => {
                self.expect(left, Kind::Number)?;
                self.expect(right, Kind::Number)?;
                Kind::Number
            }
            And | Or => {
                self.expect(left, Kind::Bool)?;
                self.expect(right, Kind::Bool)?;
                Kind::Bool
            }
            Eq | Ne => {
                let lhs = self.expr(left)?;
                let rhs = self.expr(right)?;
                compare(left, lhs, right, rhs)?;
                Kind::Bool
            }
            Lt | Lte | Gt | Gte => {
                let lhs = self.ordered(left)?;
                let rhs = self.ordered(right)?;
                compare(left, lhs, right, rhs)?;
                Kind::Bool
            }
            In | NotIn => {
                let needle = self.expr(left)?;
                let list = self.expect(right, Kind::Array)?;
                membership(left, needle, right, list)?;
                Kind::Bool
            }
        };
        Ok(Hint::plain(result))
    }

    fn ordered(&self, expr: &Expr) -> Result<Hint<'a>, Error> {
        let hint = self.expr(expr)?;
        match hint.kind() {
            Kind::Unknown | Kind::Number | Kind::String => Ok(hint),
            Kind::Bool | Kind::Null | Kind::Object | Kind::Array => {
                Err(mismatch(expr, "number or string", hint.kind()))
            }
        }
    }

    fn call(&self, function: &Function, args: &[Expr]) -> Result<Hint<'a>, Error> {
        let Function::Builtin(builtin) = function else {
            for arg in args {
                self.expr(arg)?;
            }
            return Ok(Hint::plain(Kind::Unknown));
        };
        // The parser already checked arity.
        let result = match builtin {
            Builtin::Exists | Builtin::IsMissing | Builtin::IsNull => {
                let Expr::Path(path) = &args[0] else {
                    return Err(conflict(format!(
                        "`{}` requires a path argument",
                        builtin.name()
                    )));
                };
                self.read(path)?;
                Kind::Bool
            }
            Builtin::StringLower | Builtin::StringUpper | Builtin::StringTrim => {
                self.expect(&args[0], Kind::String)?;
                Kind::String
            }
            Builtin::StringLength => {
                self.expect(&args[0], Kind::String)?;
                Kind::Number
            }
            Builtin::ListLength => {
                self.expect(&args[0], Kind::Array)?;
                Kind::Number
            }
            Builtin::ListContains => {
                let list = self.expect(&args[0], Kind::Array)?;
                let needle = self.expr(&args[1])?;
                membership(&args[1], needle, &args[0], list)?;
                Kind::Bool
            }
            Builtin::StringContains
            | Builtin::StringStartsWith
            | Builtin::StringEndsWith
            | Builtin::DateBefore
            | Builtin::DateAfter
            | Builtin::DateBetween => {
                for arg in args {
                    self.expect(arg, Kind::String)?;
                }
                Kind::Bool
            }
        };
        Ok(Hint::plain(result))
    }
}

fn common(
    items: &[Expr],
    mut read: impl FnMut(&Expr) -> Result<Kind, Error>,
) -> Result<Kind, Error> {
    let Some((first, rest)) = items.split_first() else {
        return Ok(Kind::Unknown);
    };
    let mut kind = read(first)?;
    for item in rest {
        // Even a mixed list may contain an invalid expression later on.
        if read(item)? != kind {
            kind = Kind::Unknown;
        }
    }
    Ok(kind)
}

fn membership(needle: &Expr, value: Hint<'_>, list: &Expr, array: Hint<'_>) -> Result<(), Error> {
    let item = array.item();
    if item.compatible(value) {
        return Ok(());
    }
    let expected = match list {
        Expr::Path(path) => format!("{} item of `{path}`", item.kind().name()),
        _ => format!("{} array item", item.kind().name()),
    };
    Err(mismatch(needle, &expected, value.kind()))
}

fn compare(left: &Expr, lhs: Hint<'_>, right: &Expr, rhs: Hint<'_>) -> Result<(), Error> {
    if lhs.compatible(rhs) {
        return Ok(());
    }
    Err(conflict(format!(
        "incompatible comparison: found {}{} and {}{}",
        lhs.kind().name(),
        origin(left),
        rhs.kind().name(),
        origin(right)
    )))
}

fn origin(expr: &Expr) -> String {
    match expr {
        Expr::Path(path) => format!(" at `{path}`"),
        Expr::Call { function, .. } => format!(" at `{}()`", function.name()),
        _ => String::new(),
    }
}

fn mismatch(expr: &Expr, expected: &str, actual: Kind) -> Error {
    conflict(format!(
        "expected {expected}, found {}{}",
        actual.name(),
        origin(expr)
    ))
}
