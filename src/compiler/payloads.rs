use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::expression::{self, Scope};
use crate::model::Payloads;
use crate::model::deps::{Binding, Deps};
use crate::model::raw::Payload;

use super::{Compiler, names};

pub(super) fn prepare(declarations: Vec<Payload>, compiler: &Compiler) -> Result<Payloads, Error> {
    let (phase, mut retained) = expression::Budget::prepare(&compiler.limits.compile);
    let mut scope = Scope::new(&phase);
    let mut bindings = Vec::with_capacity(declarations.len());
    for (index, declaration) in declarations.into_iter().enumerate() {
        let Payload {
            name,
            type_name,
            value,
            expression,
        } = declaration;
        if !expression::is_identifier(&name) || scope.contains(&name) {
            return Err(Error::new(
                Code::InvalidSchema,
                format!("invalid or duplicate payload name `{name}`"),
            )
            .at(Phase::Compile, format!("payloads[{index}].name")));
        }
        let (value, field, deps) = match (value, expression) {
            (Some(value), None) => (value.0, "value", Deps::default()),
            (None, Some(source)) => {
                let (value, deps) = eval(&source, &scope, compiler).map_err(|error| {
                    error.at(Phase::Compile, format!("payloads[{index}].expression"))
                })?;
                (value, "expression", deps)
            }
            _ => {
                return Err(Error::new(
                    Code::InvalidSchema,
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
                    Code::InvalidSchema,
                    format!("unknown payload type `{kind}`"),
                )
                .at(Phase::Compile, format!("payloads[{index}].type")));
            }
            if expression::type_name(&value) != kind {
                return Err(Error::new(
                    Code::InvalidSchema,
                    format!("payload `{name}` does not match declared type `{kind}`"),
                )
                .at(Phase::Compile, format!("payloads[{index}].{field}")));
            }
        }
        retained
            .charge(&value)
            .map_err(|error| error.at(Phase::Compile, format!("payloads[{index}].{field}")))?;
        bindings.push(Binding {
            name: name.clone(),
            deps,
        });
        scope.insert(name, value);
    }
    Ok(Payloads {
        bytes: retained.used(),
        values: scope.into_values(),
        declarations: bindings,
    })
}

fn eval(source: &str, scope: &Scope<'_>, compiler: &Compiler) -> Result<(Value, Deps), Error> {
    let expr = compiler.parse(source)?;
    if let Some(name) = names::unknown(&expr, |name| scope.contains(name)) {
        return Err(Error::new(
            Code::UnknownPatternReference,
            format!("undeclared or later payload `{name}`"),
        ));
    }
    let value = expression::evaluate(&expr, scope)?;
    Ok((value, Deps::expression(&expr)))
}
