use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::expression::{self, Expr};
use crate::{Error, error::Code};

/// A read-only view over the declarations visible at one source location.
pub(super) struct Names<'a> {
    pub(super) payloads: &'a HashMap<String, Value>,
    pub(super) bindings: &'a HashSet<&'a str>,
    pub(super) vars: &'a HashSet<&'a str>,
}

impl Names<'_> {
    pub(super) fn contains(&self, name: &str) -> bool {
        self.bindings.contains(name) || self.vars.contains(name) || self.payloads.contains_key(name)
    }

    pub(super) fn check(&self, expr: &Expr, rule: &str) -> Result<(), Error> {
        self.validate(expr, rule, None)
    }

    pub(super) fn condition(&self, expr: &Expr, rule: &str, current: &str) -> Result<(), Error> {
        self.validate(expr, rule, Some(current))
    }

    fn validate(&self, expr: &Expr, rule: &str, current: Option<&str>) -> Result<(), Error> {
        let missing = unknown(expr, |name| current == Some(name) || self.contains(name));
        if let Some(name) = missing {
            let code = if current.is_some() {
                Code::UnknownPatternReference
            } else {
                Code::UnknownExpressionReference
            };
            return Err(
                Error::new(code, format!("unknown expression reference `{name}`"))
                    .with_rule_id(rule.to_owned()),
            );
        }
        Ok(())
    }
}

/// Return the first unknown root in source order without collecting all references.
pub(super) fn unknown(expr: &Expr, known: impl Fn(&str) -> bool) -> Option<&str> {
    let mut missing = None;
    expression::visit(expr, &mut |node| {
        if missing.is_none()
            && let Expr::Path(path) = node
            && !known(&path.root)
        {
            missing = Some(path.root.as_str());
        }
    });
    missing
}
