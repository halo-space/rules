use crate::model::Payloads;
use crate::model::deps::{Binding, Deps};

use serde_json::Value;

use super::Compiler;
use crate::error::{Error, ErrorCode, Phase};
use crate::expression::{self, Scope};
use crate::model::raw::Payload;
use crate::size::Budget;

pub(super) fn prepare(declarations: Vec<Payload>, compiler: &Compiler) -> Result<Payloads, Error> {
    let limits = &compiler.limits;
    let calls = expression::Calls::new(limits);
    let mut scope = Scope::new().with_calls(&calls);
    let mut bindings = Vec::with_capacity(declarations.len());
    let mut budget = Budget::new("payload bytes", limits.max_payload_bytes);
    for (index, declaration) in declarations.into_iter().enumerate() {
        let Payload {
            name,
            type_name,
            value,
            expression,
        } = declaration;
        if !expression::is_identifier(&name) || scope.contains(&name) {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("invalid or duplicate payload name `{name}`"),
            )
            .at(Phase::Compile, format!("payloads[{index}].name")));
        }
        let (value, field, deps) = match (value, expression) {
            (Some(value), None) => (value, "value", Deps::default()),
            (None, Some(source)) => {
                let (value, deps) = eval(&source, &scope, compiler).map_err(|error| {
                    error.at(Phase::Compile, format!("payloads[{index}].expression"))
                })?;
                (value, "expression", deps)
            }
            _ => {
                return Err(Error::new(
                    ErrorCode::InvalidSchema,
                    format!("payload `{name}` must provide exactly one of value or expression"),
                )
                .at(Phase::Compile, format!("payloads[{index}]")));
            }
        };
        if let Some(kind) = type_name.as_deref() {
            if !matches!(
                kind,
                "string" | "number" | "boolean" | "object" | "array" | "null"
            ) {
                return Err(Error::new(
                    ErrorCode::InvalidSchema,
                    format!("unknown payload type `{kind}`"),
                )
                .at(Phase::Compile, format!("payloads[{index}].type")));
            }
            if expression::type_name(&value) != kind {
                return Err(Error::new(
                    ErrorCode::InvalidSchema,
                    format!("payload `{name}` does not match declared type `{kind}`"),
                )
                .at(Phase::Compile, format!("payloads[{index}].{field}")));
            }
        }
        budget
            .charge(&value)
            .map_err(|error| error.at(Phase::Compile, format!("payloads[{index}].{field}")))?;
        bindings.push(Binding {
            name: name.clone(),
            deps,
        });
        scope.insert(name, value);
    }
    Ok(Payloads {
        values: scope.into_values(),
        declarations: bindings,
    })
}

fn eval(source: &str, scope: &Scope<'_>, compiler: &Compiler) -> Result<(Value, Deps), Error> {
    let limits = &compiler.limits;
    let expr = compiler.parse(source)?;
    let mut missing = None;
    expression::visit(&expr, &mut |node| {
        if let expression::Expr::Path(path) = node
            && missing.is_none()
            && !scope.contains(&path.root)
        {
            missing = Some(&path.root);
        }
    });
    if let Some(name) = missing {
        return Err(Error::new(
            ErrorCode::UnknownPatternReference,
            format!("undeclared or later payload `{name}`"),
        ));
    }
    let value = expression::prepare(&expr, scope, limits.max_payload_bytes)?;
    crate::size::check_depth(&value, 0, limits.max_expression_depth, "payload depth")?;
    Ok((value, Deps::expression(&expr)))
}
