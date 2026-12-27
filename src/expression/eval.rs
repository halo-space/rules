use serde_json::Value;

use super::ast::{BinaryOp, Builtin, Expr, Path, UnaryOp};
use super::function::Function;
use super::items::Items;
use super::operand::Operand;
use super::path::Presence;
use super::scope::Scope;
use super::value::eval_error;
use super::{arithmetic, compare};
use crate::Error;

mod stack;
use stack::{Frame, Stack};

pub(crate) fn evaluate(expr: &Expr, scope: &Scope<'_>) -> Result<Value, Error> {
    operand(expr, scope).map(Operand::into_owned)
}

/// Finish evaluation once. The caller decides when the result needs ownership.
pub(crate) fn operand<'a, 'input>(
    expr: &'a Expr,
    scope: &'a Scope<'input>,
) -> Result<Operand<'a, 'input>, Error> {
    let mut stack = Stack::new(scope.budget.pending);
    run(expr, scope, &mut stack).map_err(|error| stack.locate(error))
}

fn run<'a, 'input>(
    mut expr: &'a Expr,
    scope: &'a Scope<'input>,
    stack: &mut Stack<'a, 'input>,
) -> Result<Operand<'a, 'input>, Error> {
    'eval: loop {
        let mut value = match expr {
            Expr::Literal(value) => {
                scope.budget.values.check(value)?;
                Operand::Local(value)
            }
            Expr::Path(_)
            | Expr::Call {
                function: Function::Builtin(Builtin::Exists | Builtin::IsMissing | Builtin::IsNull),
                ..
            } => {
                let (path, test) = access(expr)?;
                if let Some(slot) = scope.pending(path) {
                    let source = &slot.var.value;
                    stack.push(Frame::Read(slot, expr))?;
                    expr = source;
                    continue;
                }
                read(path, test, scope)?
            }
            Expr::Array(items) | Expr::Call { args: items, .. } => {
                let group = match expr {
                    Expr::Call { function, .. } => {
                        Items::args(function, items.len(), scope.budget.args)?
                    }
                    _ => Items::array(items.len(), scope.budget.values)?,
                };
                if let Some((first, rest)) = items.split_first() {
                    stack.push(Frame::Items(group, rest))?;
                    expr = first;
                    continue;
                }
                group.finish(scope.budget)?
            }
            Expr::Unary { op, expr: inner } => {
                stack.push(Frame::Unary(*op))?;
                expr = inner;
                continue;
            }
            Expr::Binary { left, op, right } => {
                stack.push(Frame::Left(*op, right))?;
                expr = left;
                continue;
            }
        };
        loop {
            let Some(frame) = stack.pop() else {
                return Ok(value);
            };
            value = Operand::Owned(match frame {
                Frame::Read(slot, origin) => {
                    let cached = slot.store(value)?;
                    // A bare read can borrow the just-checked result. Projections
                    // and presence tests still need their own path semantics.
                    if matches!(origin, Expr::Path(path) if path.fields.is_empty()) {
                        value = Operand::Local(cached);
                        continue;
                    }
                    expr = origin;
                    continue 'eval;
                }
                Frame::Unary(UnaryOp::Not) => scope
                    .budget
                    .values
                    .checked(Value::Bool(!value.boolean()?))?,
                Frame::Unary(UnaryOp::Neg) => scope
                    .budget
                    .values
                    .checked(arithmetic::negate(&value.resolve())?)?,
                Frame::Left(op, right) => {
                    match op {
                        BinaryOp::And if !value.boolean()? => continue,
                        BinaryOp::Or if value.boolean()? => continue,
                        BinaryOp::And | BinaryOp::Or => stack.push(Frame::Boolean)?,
                        _ => stack.push(Frame::Right(op, value))?,
                    }
                    expr = right;
                    continue 'eval;
                }
                Frame::Right(op, left) => scope.budget.values.checked(match op {
                    BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Rem => arithmetic::evaluate(&left.resolve(), op, &value.resolve())?,
                    _ => compare::evaluate(left, op, value)?,
                })?,
                Frame::Boolean => Value::Bool(value.boolean()?),
                Frame::Items(mut group, rest) => {
                    group.push(value)?;
                    if let Some((next, tail)) = rest.split_first() {
                        stack.push(Frame::Items(group, tail))?;
                        expr = next;
                        continue 'eval;
                    }
                    value = group.finish(scope.budget)?;
                    continue;
                }
            });
        }
    }
}

fn access(expr: &Expr) -> Result<(&Path, Option<Builtin>), Error> {
    match expr {
        Expr::Path(path) => Ok((path, None)),
        Expr::Call {
            function: Function::Builtin(function),
            args,
        } => match args.as_slice() {
            [Expr::Path(path)] => Ok((path, Some(*function))),
            _ => Err(eval_error(format!(
                "function `{}` requires a path argument",
                function.name()
            ))),
        },
        _ => unreachable!("only paths and presence tests read a binding"),
    }
}

fn read<'a, 'input>(
    path: &Path,
    test: Option<Builtin>,
    scope: &'a Scope<'input>,
) -> Result<Operand<'a, 'input>, Error> {
    let Some(function) = test else {
        return scope.read(path);
    };
    let state = scope.presence(path);
    let result = Value::Bool(match function {
        Builtin::Exists => !matches!(state, Presence::Missing),
        Builtin::IsMissing => matches!(state, Presence::Missing),
        Builtin::IsNull => matches!(state, Presence::Null),
        _ => unreachable!("only presence builtins inspect a path"),
    });
    scope.budget.values.checked(result).map(Operand::Owned)
}
