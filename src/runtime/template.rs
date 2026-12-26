use serde_json::{Map, Value};

use crate::Error;
use crate::error::{Path, Phase};
use crate::expression::{Scope, evaluate};
use crate::json::depth;
use crate::model::compiled::Template;
use crate::size::Budget;

mod text;

/// The caller already reserved the surrounding action, including an empty
/// object. Only its fields need space in this rendering pass.
pub(super) fn object(
    template: Option<&Template>,
    scope: &Scope<'_>,
    mut budget: Budget,
    path: &Path<'_>,
) -> Result<Value, Error> {
    match template {
        Some(Template::Object(items)) => fields(items, scope, &mut budget, path, 1)
            .map_err(|error| path.locate(error, Phase::Action)),
        None => Ok(Value::Object(Map::new())),
        Some(_) => unreachable!("action templates are validated as objects"),
    }
}

fn fields(
    items: &[(String, Template)],
    scope: &Scope<'_>,
    budget: &mut Budget,
    path: &Path<'_>,
    parents: usize,
) -> Result<Value, Error> {
    budget.reserve(items.len().saturating_sub(1))?;
    budget.reserve(items.len())?;
    let mut object = Map::new();
    for (key, item) in items {
        let field = Path::Key(path, key);
        budget
            .charge(key)
            .map_err(|error| field.locate(error, Phase::Action))?;
        let value = render(item, scope, budget, &field, parents)
            .map_err(|error| field.locate(error, Phase::Action))?;
        object.insert(key.clone(), value);
    }
    Ok(Value::Object(object))
}

fn render(
    template: &Template,
    scope: &Scope<'_>,
    budget: &mut Budget,
    path: &Path<'_>,
    parents: usize,
) -> Result<Value, Error> {
    match template {
        Template::Value(value) => {
            budget.charge(value)?;
            Ok(value.clone())
        }
        Template::Expression(expr) => {
            let value = evaluate(expr, scope)?;
            // Only whole expressions insert subtrees. Avoid walking the result
            // again when even the deepest permitted value would fit.
            if parents + scope.max_depth() > depth::MAX {
                depth::check(&value, parents, depth::MAX, "template depth")?;
            }
            budget.charge(&value)?;
            Ok(value)
        }
        Template::Interpolation(parts) => text::render(parts, scope, budget),
        Template::Array(items) => {
            budget.array(items.len())?;
            let mut values = Vec::new();
            for (index, item) in items.iter().enumerate() {
                let child = Path::Index(path, index);
                values.push(
                    render(item, scope, budget, &child, parents + 1)
                        .map_err(|error| child.locate(error, Phase::Action))?,
                );
            }
            Ok(Value::Array(values))
        }
        Template::Object(items) => {
            budget.reserve(2)?;
            fields(items, scope, budget, path, parents + 1)
        }
    }
}
