use std::io::{self, Write};

use serde_json::Value;

use crate::expression::{Operand, Scope, operand};
use crate::model::compiled::TemplatePart;
use crate::size::Budget;
use crate::{Error, error::Code};

pub(super) fn render(
    parts: &[TemplatePart],
    scope: &Scope<'_>,
    budget: &mut Budget,
) -> Result<Value, Error> {
    budget.reserve(2)?; // Outer string quotes.
    let mut text = Text {
        bytes: Vec::new(),
        budget,
        error: None,
    };
    for part in parts {
        match part {
            TemplatePart::Text(raw) => text.append(raw.as_bytes())?,
            TemplatePart::Expression(expr) => match operand(expr, scope)? {
                Operand::Text(raw) => text.append(raw.as_bytes())?,
                Operand::Input(Value::Null)
                | Operand::Local(Value::Null)
                | Operand::Owned(Value::Null) => {}
                Operand::Input(Value::String(raw)) | Operand::Local(Value::String(raw)) => {
                    text.append(raw.as_bytes())?;
                }
                Operand::Owned(Value::String(raw)) => text.append(raw.as_bytes())?,
                value => {
                    if let Err(error) = serde_json::to_writer(&mut text, &value) {
                        return Err(text.error.unwrap_or_else(|| invalid(error)));
                    }
                }
            },
        }
    }
    String::from_utf8(text.bytes)
        .map(Value::String)
        .map_err(invalid)
}

fn invalid(error: impl std::fmt::Display) -> Error {
    Error::new(
        Code::ExpressionEvaluation,
        format!("invalid template text: {error}"),
    )
}

/// Charge the encoded outer string before appending each raw UTF-8 chunk.
/// Nested JSON is streamed directly into the same buffer.
struct Text<'a> {
    bytes: Vec<u8>,
    budget: &'a mut Budget,
    error: Option<Error>,
}

impl Text<'_> {
    fn append(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.budget.reserve(bytes.len())?;
        for byte in bytes {
            match byte {
                b'"' | b'\\' | b'\n' | b'\r' | b'\t' | 8 | 12 => self.budget.reserve(1)?,
                0..=31 => self.budget.reserve(5)?,
                _ => {}
            }
        }
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
}

impl Write for Text<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.append(bytes).map_err(|error| {
            self.error = Some(error);
            io::ErrorKind::FileTooLarge
        })?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expression::Expr;
    use serde_json::json;

    #[test]
    fn fragments_match_the_encoded_json_string() {
        let controls: String = ('\0'..='\u{1f}').collect();
        let raw = format!("引号\"\\🙂{controls}");
        let nested = json!({"name":[raw,42,null]});
        let expected = Value::String(format!("text={raw}{nested}"));
        let size = serde_json::to_vec(&expected).unwrap().len();
        let parts = [
            TemplatePart::Text("text=".into()),
            TemplatePart::Expression(Expr::Literal(Value::String(raw))),
            TemplatePart::Expression(Expr::Literal(Value::Null)),
            TemplatePart::Expression(Expr::Literal(nested)),
        ];
        let budget = crate::expression::Budget::run(&crate::limits::Run::default());
        let scope = Scope::new(&budget);
        let mut exact = Budget::new("decision bytes", size);
        assert_eq!(render(&parts, &scope, &mut exact).unwrap(), expected);
        assert_eq!(exact.used(), size);
        let mut short = Budget::new("decision bytes", size - 1);
        assert_eq!(
            render(&parts, &scope, &mut short).unwrap_err().code(),
            Code::ResourceLimitExceeded
        );
    }
}
