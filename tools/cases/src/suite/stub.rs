//! Only fixed, suite-local callbacks are available to the compiler.
use rules::Compiler;
use serde_json::Value;

use super::Record;
use crate::Result;

pub(super) struct Stub {
    name: String,
    arity: usize,
    reply: std::result::Result<Value, String>,
    path: String,
}

impl Stub {
    pub fn parse(mut input: Record) -> Result<Self> {
        let name = input.read("name")?;
        let arity = input.read("arity")?;
        let reply = if input.has("error") {
            Err(input.read("error")?)
        } else {
            Ok(input.take("value")?)
        };
        let path = input.path.clone();
        input.finish()?;
        Ok(Self {
            name,
            arity,
            reply,
            path,
        })
    }

    pub fn register(self, compiler: &mut Compiler) -> Result<()> {
        compiler
            .register(&self.name, self.arity, move |_| self.reply.clone())
            .map_err(|error| format!("{}.name: {error}", self.path).into())
    }
}
