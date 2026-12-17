use serde_json::Value;

use super::ast::{BinaryOp, Builtin, Expr, Path, UnaryOp};
use super::equality::evaluate_comparison;
use super::function::Function;
use super::items::Items;
use super::number::{evaluate_arithmetic, negate_number};
use super::path::Presence;
use super::scope::{Scope, Slot};
use super::value::{as_bool, eval_error};
use crate::error::Error;

// A var can reference a long chain of earlier declarations. Keep pending
// operations on the heap and visit only the branch selected by && or ||.
enum Frame<'a> {
    Read(&'a Slot<'a>, &'a Expr),
    Unary(UnaryOp),
    Left(BinaryOp, &'a Expr),
    Right(BinaryOp, Value),
    Boolean,
    Items(Items<'a>, &'a [Expr]),
}

pub(crate) fn evaluate(expr: &Expr, scope: &Scope<'_>) -> Result<Value, Error> {
    let mut stack = Vec::new();
    run(expr, scope, &mut stack, None).map_err(|error| {
        for frame in stack.iter().rev() {
            if let Frame::Read(slot, _) = frame {
                return error.with_path(slot.var.path.clone());
            }
        }
        error
    })
}

/// Evaluates a compile-time expression with bounded array construction.
pub(crate) fn prepare(expr: &Expr, scope: &Scope<'_>, max_bytes: usize) -> Result<Value, Error> {
    run(expr, scope, &mut Vec::new(), Some(max_bytes))
}

fn run<'a>(
    mut expr: &'a Expr,
    scope: &'a Scope<'a>,
    stack: &mut Vec<Frame<'a>>,
    max_bytes: Option<usize>,
) -> Result<Value, Error> {
    'eval: loop {
        let mut value = match expr {
            Expr::Literal(value) => value.clone(),
            Expr::Path(_)
            | Expr::Call {
                function: Function::Builtin(Builtin::Exists | Builtin::IsMissing | Builtin::IsNull),
                ..
            } => {
                let (path, test) = access(expr)?;
                if let Some(slot) = scope.pending(path) {
                    stack.push(Frame::Read(slot, expr));
                    expr = &slot.var.value;
                    continue;
                }
                match test {
                    Some(function) => presence(function, path, scope),
                    None => scope.read(path)?,
                }
            }
            Expr::Array(items) | Expr::Call { args: items, .. } => {
                let group = match expr {
                    Expr::Call { function, .. } => Items::args(function, items.len()),
                    _ => Items::array(items.len(), max_bytes)?,
                };
                if let Some((first, rest)) = items.split_first() {
                    stack.push(Frame::Items(group, rest));
                    expr = first;
                    continue;
                }
                group.finish(scope.calls)?
            }
            Expr::Unary { op, expr: inner } => {
                stack.push(Frame::Unary(*op));
                expr = inner;
                continue;
            }
            Expr::Binary { left, op, right } => {
                stack.push(Frame::Left(*op, right));
                expr = left;
                continue;
            }
        };
        while let Some(frame) = stack.pop() {
            value = match frame {
                Frame::Read(slot, origin) => {
                    let _ = slot.value.set(value);
                    expr = origin;
                    continue 'eval;
                }
                Frame::Unary(UnaryOp::Not) => Value::Bool(!as_bool(&value)?),
                Frame::Unary(UnaryOp::Neg) => negate_number(&value)?,
                Frame::Left(op, right) => {
                    match op {
                        BinaryOp::And if !as_bool(&value)? => continue,
                        BinaryOp::Or if as_bool(&value)? => continue,
                        BinaryOp::And | BinaryOp::Or => stack.push(Frame::Boolean),
                        _ => stack.push(Frame::Right(op, value)),
                    }
                    expr = right;
                    continue 'eval;
                }
                Frame::Right(op, left) => match op {
                    BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Rem => evaluate_arithmetic(&left, op, &value)?,
                    _ => evaluate_comparison(&left, op, &value)?,
                },
                Frame::Boolean => Value::Bool(as_bool(&value)?),
                Frame::Items(mut group, rest) => {
                    group.push(value)?;
                    if let Some((next, tail)) = rest.split_first() {
                        stack.push(Frame::Items(group, tail));
                        expr = next;
                        continue 'eval;
                    }
                    group.finish(scope.calls)?
                }
            };
        }
        return Ok(value);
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

fn presence(function: Builtin, path: &Path, scope: &Scope<'_>) -> Value {
    let state = scope.presence(path);
    Value::Bool(match function {
        Builtin::Exists => !matches!(state, Presence::Missing),
        Builtin::IsMissing => matches!(state, Presence::Missing),
        Builtin::IsNull => matches!(state, Presence::Null),
        _ => unreachable!("only presence builtins inspect a path"),
    })
}
