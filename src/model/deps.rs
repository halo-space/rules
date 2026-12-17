use serde::Serialize;

use crate::expression::{self, Expr};
use crate::model::compiled::{Condition, Predicate, Template, TemplatePart};

/// A declared payload or local variable and its direct dependencies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Binding {
    pub name: String,
    pub deps: Deps,
}

/// Unique paths and function names in lexical order, including untaken branches.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Deps {
    pub reads: Vec<String>,
    pub calls: Vec<String>,
}

impl Deps {
    pub(crate) fn expression(expr: &Expr) -> Self {
        let mut deps = Self::default();
        deps.add(expr);
        deps.finish()
    }

    pub(crate) fn condition(condition: Option<&Condition>) -> Self {
        let mut deps = Self::default();
        if let Some(condition) = condition {
            for predicate in &condition.predicates {
                let (Predicate::Alpha(expr) | Predicate::Join(expr)) = predicate;
                deps.add(expr);
            }
        }
        deps.finish()
    }

    pub(crate) fn template(template: Option<&Template>) -> Self {
        let mut deps = Self::default();
        if let Some(template) = template {
            deps.walk(template);
        }
        deps.finish()
    }

    fn walk(&mut self, template: &Template) {
        match template {
            Template::Value(_) => {}
            Template::Expression(expr) => self.add(expr),
            Template::Interpolation(parts) => {
                for part in parts {
                    if let TemplatePart::Expression(expr) = part {
                        self.add(expr);
                    }
                }
            }
            Template::Array(items) => items.iter().for_each(|item| self.walk(item)),
            Template::Object(items) => items.iter().for_each(|(_, item)| self.walk(item)),
        }
    }

    fn add(&mut self, expr: &Expr) {
        expression::visit(expr, &mut |node| match node {
            Expr::Path(path) if path.fields.is_empty() => self.reads.push(path.root.clone()),
            Expr::Path(path) => self.reads.push(path.to_string()),
            Expr::Call { function, .. } => self.calls.push(function.name().to_owned()),
            _ => {}
        });
    }

    fn finish(mut self) -> Self {
        for list in [&mut self.reads, &mut self.calls] {
            list.sort_unstable();
            list.dedup();
        }
        self
    }
}
