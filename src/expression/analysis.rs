use std::collections::HashSet;

use super::ast::{BinaryOp, Expr, Path};

pub(crate) fn references(expr: &Expr) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut references = Vec::new();
    collect_references(expr, &mut seen, &mut references);
    references
}

pub(crate) fn split_conjunction(expr: Expr) -> Vec<Expr> {
    let mut predicates = Vec::new();
    collect_conjunction(expr, &mut predicates);
    predicates
}

fn collect_conjunction(expr: Expr, predicates: &mut Vec<Expr>) {
    match expr {
        Expr::Binary {
            left,
            op: BinaryOp::And,
            right,
        } => {
            collect_conjunction(*left, predicates);
            collect_conjunction(*right, predicates);
        }
        expr => predicates.push(expr),
    }
}

pub(crate) fn equality_paths(expr: &Expr) -> Option<(&Path, &Path)> {
    let Expr::Binary {
        left,
        op: BinaryOp::Eq,
        right,
    } = expr
    else {
        return None;
    };
    let (Expr::Path(left), Expr::Path(right)) = (left.as_ref(), right.as_ref()) else {
        return None;
    };
    Some((left, right))
}

fn collect_references(expr: &Expr, seen: &mut HashSet<String>, references: &mut Vec<String>) {
    match expr {
        Expr::Literal(_) => {}
        Expr::Array(items) => {
            for item in items {
                collect_references(item, seen, references);
            }
        }
        Expr::Path(path) => {
            if seen.insert(path.root.clone()) {
                references.push(path.root.clone());
            }
        }
        Expr::Call { args, .. } => {
            for arg in args {
                collect_references(arg, seen, references);
            }
        }
        Expr::Unary { expr, .. } => collect_references(expr, seen, references),
        Expr::Binary { left, right, .. } => {
            collect_references(left, seen, references);
            collect_references(right, seen, references);
        }
    }
}
