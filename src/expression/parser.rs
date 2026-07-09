use serde_json::Value;

use super::ast::{BinaryOp, Expr, Path, UnaryOp};
use super::lexer::{Token, TokenKind, lex};
use crate::error::{Error, ErrorCode};

pub(crate) fn parse(input: &str) -> Result<Expr, Error> {
    let tokens = lex(input)?;
    let mut parser = Parser::new(tokens);
    parser.parse()
}

struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    fn parse(&mut self) -> Result<Expr, Error> {
        let expr = self.parse_or()?;
        self.expect_eof()?;
        Ok(expr)
    }

    fn parse_or(&mut self) -> Result<Expr, Error> {
        let mut expr = self.parse_and()?;

        while self.matches(&TokenKind::OrOr) {
            let right = self.parse_and()?;
            expr = binary(expr, BinaryOp::Or, right);
        }

        Ok(expr)
    }

    fn parse_and(&mut self) -> Result<Expr, Error> {
        let mut expr = self.parse_equality()?;

        while self.matches(&TokenKind::AndAnd) {
            let right = self.parse_equality()?;
            expr = binary(expr, BinaryOp::And, right);
        }

        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Expr, Error> {
        let mut expr = self.parse_comparison()?;

        loop {
            if self.matches(&TokenKind::EqEq) {
                let right = self.parse_comparison()?;
                expr = binary(expr, BinaryOp::Eq, right);
            } else if self.matches(&TokenKind::NotEq) {
                let right = self.parse_comparison()?;
                expr = binary(expr, BinaryOp::Ne, right);
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, Error> {
        let mut expr = self.parse_unary()?;

        loop {
            let op = if self.matches(&TokenKind::Gt) {
                Some(BinaryOp::Gt)
            } else if self.matches(&TokenKind::Gte) {
                Some(BinaryOp::Gte)
            } else if self.matches(&TokenKind::Lt) {
                Some(BinaryOp::Lt)
            } else if self.matches(&TokenKind::Lte) {
                Some(BinaryOp::Lte)
            } else {
                None
            };

            if let Some(op) = op {
                let right = self.parse_unary()?;
                expr = binary(expr, op, right);
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, Error> {
        if self.matches(&TokenKind::Bang) {
            let expr = self.parse_unary()?;
            return Ok(Expr::Unary {
                op: UnaryOp::Not,
                expr: Box::new(expr),
            });
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, Error> {
        match self.advance().kind {
            TokenKind::String(value) => Ok(Expr::Literal(Value::String(value))),
            TokenKind::Number(value) => Ok(Expr::Literal(Value::Number(value))),
            TokenKind::Bool(value) => Ok(Expr::Literal(Value::Bool(value))),
            TokenKind::Null => Ok(Expr::Literal(Value::Null)),
            TokenKind::Identifier(root) => self.parse_path(root),
            TokenKind::LeftParen => {
                let expr = self.parse_or()?;
                self.consume(&TokenKind::RightParen, "expected `)` after expression")?;
                Ok(expr)
            }
            other => Err(parse_error(format!("expected expression, found {other:?}"))),
        }
    }

    fn parse_path(&mut self, root: String) -> Result<Expr, Error> {
        let mut fields = Vec::new();

        while self.matches(&TokenKind::Dot) {
            match self.advance().kind {
                TokenKind::Identifier(field) => fields.push(field),
                other => {
                    return Err(parse_error(format!(
                        "expected field name after `.`, found {other:?}"
                    )));
                }
            }
        }

        Ok(Expr::Path(Path { root, fields }))
    }

    fn matches(&mut self, expected: &TokenKind) -> bool {
        if self.check(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn consume(&mut self, expected: &TokenKind, message: &str) -> Result<(), Error> {
        if self.matches(expected) {
            Ok(())
        } else {
            Err(parse_error(message))
        }
    }

    fn expect_eof(&self) -> Result<(), Error> {
        if matches!(self.peek().kind, TokenKind::Eof) {
            Ok(())
        } else {
            Err(parse_error("unexpected token after expression"))
        }
    }

    fn check(&self, expected: &TokenKind) -> bool {
        std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(expected)
    }

    fn advance(&mut self) -> Token {
        let token = self.peek().clone();
        if !matches!(token.kind, TokenKind::Eof) {
            self.current += 1;
        }
        token
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }
}

fn binary(left: Expr, op: BinaryOp, right: Expr) -> Expr {
    Expr::Binary {
        left: Box::new(left),
        op,
        right: Box::new(right),
    }
}

fn parse_error(message: impl Into<String>) -> Error {
    Error::new(ErrorCode::ExpressionParseError, message)
}
