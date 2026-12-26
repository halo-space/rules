use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use serde_json::Value;

use super::ast::Builtin;
use super::value::eval_error;
use super::{builtins, calls::Calls, is_identifier};
use crate::{Error, error::Code};

type Callback = dyn Fn(&[Value]) -> Result<Value, String> + Send + Sync;

#[derive(Debug, Default, Clone)]
pub(crate) struct Functions(HashMap<String, Arc<Custom>>);

impl Functions {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn register(
        &mut self,
        name: &str,
        arity: usize,
        call: impl Fn(&[Value]) -> Result<Value, String> + Send + Sync + 'static,
    ) -> Result<(), Error> {
        if !name.split('.').all(is_identifier) {
            return Err(Error::new(
                Code::InvalidSchema,
                format!("invalid function name `{name}`"),
            ));
        }
        if Builtin::parse(name).is_some() || self.0.contains_key(name) {
            return Err(Error::new(
                Code::InvalidSchema,
                format!("function `{name}` is already defined"),
            ));
        }
        self.0.insert(
            name.to_owned(),
            Arc::new(Custom {
                name: name.to_owned(),
                arity,
                call: Box::new(call),
            }),
        );
        Ok(())
    }

    pub(super) fn resolve(&self, name: &str) -> Option<Function> {
        Builtin::parse(name)
            .map(Function::Builtin)
            .or_else(|| self.0.get(name).cloned().map(Function::Custom))
    }
}

pub(crate) struct Custom {
    name: String,
    arity: usize,
    call: Box<Callback>,
}

impl fmt::Debug for Custom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Custom")
            .field("name", &self.name)
            .field("arity", &self.arity)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Function {
    Builtin(Builtin),
    Custom(Arc<Custom>),
}

impl Function {
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Builtin(f) => f.name(),
            Self::Custom(f) => &f.name,
        }
    }

    pub(super) fn arity(&self) -> usize {
        match self {
            Self::Builtin(f) => f.arity(),
            Self::Custom(f) => f.arity,
        }
    }

    pub(super) fn call(&self, args: &[Value], calls: &Calls) -> Result<Value, Error> {
        match self {
            Self::Builtin(f) => builtins::call(*f, args),
            Self::Custom(f) => {
                calls.reserve()?;
                let result = (f.call)(args)
                    .map_err(|message| eval_error(format!("function `{}`: {message}", f.name)))?;
                calls.charge(&result)?;
                Ok(result)
            }
        }
    }
}
