use serde_json::Value;

use super::parse_error;
use crate::Error;
use crate::expression::ast::{BinaryOp, Expr, UnaryOp};
use crate::expression::function::Function;
use crate::limits::resource_limit_error;

pub(super) struct Parsed {
    pub(super) expr: Expr,
    depth: usize,
}

pub(super) enum Kind {
    Array,
    Call(Function),
}

/// Every child has already passed the fixed depth ceiling before its
/// parent adds one level. Node count and tree depth are independent.
pub(super) struct Tree {
    nodes: usize,
    max_nodes: usize,
    max_depth: usize,
}

impl Tree {
    pub(super) fn new(max_nodes: usize, max_depth: usize) -> Self {
        Self {
            nodes: 0,
            max_nodes,
            max_depth,
        }
    }

    pub(super) fn leaf(&mut self, expr: Expr) -> Result<Parsed, Error> {
        self.node(expr, 1)
    }

    pub(super) fn unary(&mut self, op: UnaryOp, parsed: Parsed) -> Result<Parsed, Error> {
        if op == UnaryOp::Neg
            && let Expr::Literal(Value::Number(number)) = &parsed.expr
            && number.as_u64().is_some_and(|n| n > i64::MIN.unsigned_abs())
        {
            return Err(parse_error("integer literal is outside JSON range"));
        }
        let depth = parsed.depth + 1;
        self.node(
            Expr::Unary {
                op,
                expr: Box::new(parsed.expr),
            },
            depth,
        )
    }

    pub(super) fn binary(
        &mut self,
        left: Parsed,
        op: BinaryOp,
        right: Parsed,
    ) -> Result<Parsed, Error> {
        let depth = left.depth.max(right.depth) + 1;
        self.node(
            Expr::Binary {
                left: Box::new(left.expr),
                op,
                right: Box::new(right.expr),
            },
            depth,
        )
    }

    pub(super) fn collection(&mut self, kind: Kind, items: Vec<Parsed>) -> Result<Parsed, Error> {
        if let Kind::Call(function) = &kind
            && items.len() != function.arity()
        {
            return Err(parse_error(format!(
                "function `{}` expects {} arguments, got {}",
                function.name(),
                function.arity(),
                items.len()
            )));
        }
        let depth = items.iter().map(|item| item.depth).max().unwrap_or(0) + 1;
        let values = items.into_iter().map(|item| item.expr).collect();
        let expr = match kind {
            Kind::Array => Expr::Array(values),
            Kind::Call(function) => Expr::Call {
                function,
                args: values,
            },
        };
        self.node(expr, depth)
    }

    fn node(&mut self, expr: Expr, depth: usize) -> Result<Parsed, Error> {
        let attempted = self.nodes.checked_add(1).ok_or_else(|| {
            resource_limit_error("expression AST nodes", self.max_nodes, usize::MAX)
        })?;
        if attempted > self.max_nodes {
            return Err(resource_limit_error(
                "expression AST nodes",
                self.max_nodes,
                attempted,
            ));
        }
        if depth > self.max_depth {
            return Err(resource_limit_error(
                "expression AST depth",
                self.max_depth,
                depth,
            ));
        }
        self.nodes = attempted;
        Ok(Parsed { expr, depth })
    }
}
