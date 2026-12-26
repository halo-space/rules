use serde_json::Number;

use crate::Error;
use crate::error::Code;
use crate::limits::resource_limit_error;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Token {
    pub kind: TokenKind,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TokenKind {
    Identifier(String),
    String(String),
    Number(Number),
    Bool(bool),
    Null,
    Dot,
    Comma,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Gt,
    Gte,
    Lt,
    Lte,
    AndAnd,
    OrOr,
    Bang,
    Question,
    In,
    Not,
    Eof,
}

pub(crate) fn lex(input: &str, max_tokens: usize) -> Result<Vec<Token>, Error> {
    let mut lexer = Lexer::new(input);
    lexer.lex(max_tokens)
}

struct Lexer<'a> {
    input: &'a str,
    chars: Vec<char>,
    current: usize,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            chars: input.chars().collect(),
            current: 0,
        }
    }

    fn lex(&mut self, max_tokens: usize) -> Result<Vec<Token>, Error> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.peek() {
            match ch {
                ch if ch.is_whitespace() => {
                    self.advance();
                }
                '.' | ',' | '(' | ')' | '[' | ']' | '+' | '-' | '*' | '/' | '%' => {
                    tokens.push(token(self.read_symbol(ch)));
                }
                '!' => {
                    self.advance();
                    if self.match_char('=') {
                        tokens.push(token(TokenKind::NotEq));
                    } else {
                        tokens.push(token(TokenKind::Bang));
                    }
                }
                '?' => {
                    self.advance();
                    tokens.push(token(TokenKind::Question));
                }
                '=' => {
                    self.advance();
                    self.expect_char('=')?;
                    tokens.push(token(TokenKind::EqEq));
                }
                '>' => {
                    self.advance();
                    if self.match_char('=') {
                        tokens.push(token(TokenKind::Gte));
                    } else {
                        tokens.push(token(TokenKind::Gt));
                    }
                }
                '<' => {
                    self.advance();
                    if self.match_char('=') {
                        tokens.push(token(TokenKind::Lte));
                    } else {
                        tokens.push(token(TokenKind::Lt));
                    }
                }
                '&' => {
                    self.advance();
                    self.expect_char('&')?;
                    tokens.push(token(TokenKind::AndAnd));
                }
                '|' => {
                    self.advance();
                    self.expect_char('|')?;
                    tokens.push(token(TokenKind::OrOr));
                }
                '\'' | '"' => {
                    tokens.push(token(TokenKind::String(self.read_string(ch)?)));
                }
                '0'..='9' => {
                    tokens.push(token(TokenKind::Number(self.read_number()?)));
                }
                ch if is_identifier_start(ch) => {
                    tokens.push(token(self.read_identifier()));
                }
                other => {
                    return Err(parse_error(format!("unexpected character: {other}")));
                }
            }

            if tokens.len() > max_tokens {
                return Err(resource_limit_error(
                    "expression tokens",
                    max_tokens,
                    tokens.len(),
                ));
            }
        }

        tokens.push(token(TokenKind::Eof));
        Ok(tokens)
    }

    fn read_string(&mut self, quote: char) -> Result<String, Error> {
        self.advance();
        let mut value = String::new();

        while let Some(ch) = self.peek() {
            self.advance();

            if ch == quote {
                return Ok(value);
            }

            if ch == '\\' {
                value.push(self.read_escape()?);
            } else {
                value.push(ch);
            }
        }

        Err(parse_error("unterminated string literal"))
    }

    fn read_symbol(&mut self, symbol: char) -> TokenKind {
        self.advance();
        match symbol {
            '.' => TokenKind::Dot,
            ',' => TokenKind::Comma,
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            '[' => TokenKind::LeftBracket,
            ']' => TokenKind::RightBracket,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,
            _ => unreachable!("symbol dispatch is exhaustive"),
        }
    }

    fn read_escape(&mut self) -> Result<char, Error> {
        match self.peek() {
            Some('n') => {
                self.advance();
                Ok('\n')
            }
            Some('r') => {
                self.advance();
                Ok('\r')
            }
            Some('t') => {
                self.advance();
                Ok('\t')
            }
            Some('\\') => {
                self.advance();
                Ok('\\')
            }
            Some('\'') => {
                self.advance();
                Ok('\'')
            }
            Some('"') => {
                self.advance();
                Ok('"')
            }
            Some(other) => Err(parse_error(format!("unsupported escape: \\{other}"))),
            None => Err(parse_error("unterminated string escape")),
        }
    }

    fn read_number(&mut self) -> Result<Number, Error> {
        let start = self.current;

        self.read_digits();

        if self.peek() == Some('.') {
            self.advance();
            self.read_digits();
        }

        let source: String = self.chars[start..self.current].iter().collect();
        let decimal = source.contains('.');
        if !decimal && source.parse::<u64>().is_err() {
            return Err(parse_error("integer literal is outside JSON range"));
        }
        let number = serde_json::from_str::<Number>(&source)
            .map_err(|_| parse_error("invalid number literal"))?;
        // With arbitrary_precision serde_json can retain a decimal beyond f64.
        if decimal && !number.as_f64().is_some_and(f64::is_finite) {
            return Err(parse_error("decimal literal is outside the finite range"));
        }
        Ok(number)
    }

    fn read_digits(&mut self) {
        while matches!(self.peek(), Some('0'..='9')) {
            self.advance();
        }
    }

    fn read_identifier(&mut self) -> TokenKind {
        let start = self.current;
        self.advance();

        while matches!(self.peek(), Some(ch) if is_identifier_continue(ch)) {
            self.advance();
        }

        let text: String = self.chars[start..self.current].iter().collect();
        match text.as_str() {
            "true" => TokenKind::Bool(true),
            "false" => TokenKind::Bool(false),
            "null" => TokenKind::Null,
            "in" => TokenKind::In,
            "not" => TokenKind::Not,
            _ => TokenKind::Identifier(text),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.current).copied()
    }

    fn advance(&mut self) {
        self.current += 1;
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect_char(&mut self, expected: char) -> Result<(), Error> {
        if self.match_char(expected) {
            Ok(())
        } else {
            Err(parse_error(format!(
                "expected `{expected}` in expression `{}`",
                self.input
            )))
        }
    }
}

fn token(kind: TokenKind) -> Token {
    Token { kind }
}

fn parse_error(message: impl Into<String>) -> Error {
    Error::new(Code::ExpressionParse, message)
}

pub(super) fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(is_identifier_start)
        && chars.all(is_identifier_continue)
        && !matches!(value, "true" | "false" | "null" | "in" | "not")
}

fn is_identifier_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

fn is_identifier_continue(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}
