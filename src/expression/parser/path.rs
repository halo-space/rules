use super::{Parser, parse_error};
use crate::Error;
use crate::expression::ast::{Path, Segment};
use crate::expression::function::Function;
use crate::expression::lexer::TokenKind;

impl Parser<'_> {
    pub(super) fn path(&mut self, root: String) -> Result<Path, Error> {
        let mut fields = Vec::new();
        let mut optional = Vec::new();
        let mut safe_next = false;

        loop {
            if self.matches(&TokenKind::Question) {
                if !self.check(&TokenKind::Dot) && !self.check(&TokenKind::LeftBracket) {
                    return Err(parse_error("expected `.` or `[` after `?`"));
                }
                safe_next = true;
                continue;
            }
            if self.matches(&TokenKind::Dot) {
                if safe_next && self.check(&TokenKind::LeftBracket) {
                    continue;
                }
                match self.advance().kind {
                    TokenKind::Identifier(field) => {
                        fields.push(Segment::Field(field));
                        optional.push(safe_next);
                        safe_next = false;
                    }
                    other => {
                        return Err(parse_error(format!(
                            "expected field name after `.`, found {other:?}"
                        )));
                    }
                }
            } else if self.matches(&TokenKind::LeftBracket) {
                let segment = match self.advance().kind {
                    TokenKind::Number(number) => {
                        let text = number.to_string();
                        let index = text.parse::<usize>().map_err(|_| {
                            parse_error("array index must be a non-negative integer")
                        })?;
                        Segment::Index(index)
                    }
                    TokenKind::String(key) => Segment::Key(key),
                    other => {
                        return Err(parse_error(format!(
                            "expected numeric index or string key, found {other:?}"
                        )));
                    }
                };
                self.consume(&TokenKind::RightBracket, "expected `]` after index")?;
                fields.push(segment);
                optional.push(safe_next);
                safe_next = false;
            } else {
                break;
            }
        }

        if safe_next {
            return Err(parse_error("expected path segment after `?.`"));
        }
        Ok(Path {
            root,
            fields,
            optional,
        })
    }

    pub(super) fn function(&self, path: Path) -> Result<Function, Error> {
        let invalid = || parse_error("function names cannot contain optional or index access");
        if path.optional.contains(&true) {
            return Err(invalid());
        }
        let mut name = path.root;
        for segment in path.fields {
            let Segment::Field(field) = segment else {
                return Err(invalid());
            };
            name.push('.');
            name.push_str(&field);
        }
        self.functions
            .resolve(&name)
            .ok_or_else(|| parse_error(format!("unknown function `{name}`")))
    }
}
