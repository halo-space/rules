use std::collections::HashSet;

use super::ast::{BinaryOp, Expr, Path};

pub(crate) fn references(expr: &Expr) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut references = Vec::new();
    visit(expr, &mut |node| {
        if let Expr::Path(path) = node
            && seen.insert(path.root.as_str())
        {
            references.push(path.root.clone());
        }
    });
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

pub(crate) fn visit<'a>(expr: &'a Expr, apply: &mut impl FnMut(&'a Expr)) {
    apply(expr);
    match expr {
        Expr::Literal(_) | Expr::Path(_) => {}
        Expr::Array(items) | Expr::Call { args: items, .. } => {
            for item in items {
                visit(item, apply);
            }
        }
        Expr::Unary { expr, .. } => visit(expr, apply),
        Expr::Binary { left, right, .. } => {
            visit(left, apply);
            visit(right, apply);
        }
    }
}
