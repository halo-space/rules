use std::collections::HashMap;
use std::sync::Arc;

use crate::expression::Expr;

#[derive(Debug, Clone)]
pub(crate) struct Var {
    pub name: Arc<str>,
    pub path: String,
    pub value: Expr,
}

/// Keep the original expressions for inspection, but give each bare alias
/// the slot of its source. Validation permits references only to earlier vars.
#[derive(Debug, Clone)]
pub(crate) struct Vars {
    declarations: Box<[Var]>,
    names: HashMap<Arc<str>, usize>,
    sources: Box<[usize]>,
}

impl Vars {
    pub(crate) fn bind(declarations: Vec<Var>) -> Option<Box<Self>> {
        if declarations.is_empty() {
            return None;
        }
        let mut names = HashMap::with_capacity(declarations.len());
        let mut sources = Vec::new();
        for (index, var) in declarations.iter().enumerate() {
            let alias = match &var.value {
                Expr::Path(path) if path.fields.is_empty() => {
                    names.get(path.root.as_str()).copied()
                }
                _ => None,
            };
            let slot = alias.unwrap_or_else(|| {
                sources.push(index);
                sources.len() - 1
            });
            names.insert(Arc::clone(&var.name), slot);
        }
        Some(Box::new(Self {
            declarations: declarations.into_boxed_slice(),
            names,
            sources: sources.into_boxed_slice(),
        }))
    }

    pub(crate) fn declarations(&self) -> &[Var] {
        &self.declarations
    }

    pub(crate) fn slots(&self) -> usize {
        self.sources.len()
    }

    pub(crate) fn source(&self, index: usize) -> &Var {
        &self.declarations[self.sources[index]]
    }

    pub(crate) fn index(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied()
    }
}
