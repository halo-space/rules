use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::json::Source;

use super::Compiler;

impl Compiler {
    pub(super) fn source(&self, input: Source<'_>) -> Result<Value, Error> {
        input.read("rule bytes", self.limits.compile.max_rule_bytes, invalid)
    }
}

fn invalid(source: &serde_json::Error) -> Error {
    let error = if source.classify() == serde_json::error::Category::Data {
        Error::new(
            Code::InvalidSchema,
            format!("invalid JSON Rule IR schema: {source}"),
        )
    } else {
        Error::new(Code::InvalidJson, format!("invalid JSON Rule IR: {source}"))
    };
    error.at(Phase::Compile, "$")
}
