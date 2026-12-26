use serde_json::Value;

use super::Functions;
use super::ast::{BinaryOp, Expr, Path, UnaryOp};
use super::lexer::{Token, TokenKind, lex};
use crate::Error;
use crate::error::Code;
use crate::limits::{Compile, resource_limit_error};

mod operator;
mod path;
mod tree;

use operator::{binary, precedence};
use tree::{Kind, Parsed, Tree};

// Parsing is iterative, but later analysis, cloning and drop still walk the AST.
const MAX_DEPTH: usize = 127;

fn tokens(input: &str, limits: &Compile) -> Result<Vec<Token>, Error> {
    if input.len() > limits.max_expression_bytes {
        return Err(resource_limit_error(
            "expression bytes",
            limits.max_expression_bytes,
            input.len(),
        ));
    }

    lex(input, limits.max_expression_tokens)
}

pub(crate) fn parse(input: &str, limits: &Compile, functions: &Functions) -> Result<Expr, Error> {
    let tokens = tokens(input, limits)?;
    let mut parser = Parser::new(tokens, limits, functions);
    parser.parse()
}

/// Parse a standalone writable path without accepting arbitrary expressions.
pub(crate) fn path(input: &str, limits: &Compile) -> Result<Path, Error> {
    let tokens = tokens(input, limits)?;
    let functions = Functions::default();
    let mut parser = Parser::new(tokens, limits, &functions);
    let TokenKind::Identifier(root) = parser.advance().kind else {
        return Err(parse_error("expected binding"));
    };
    let path = parser.path(root)?;
    parser.expect_eof()?;
    Ok(path)
}

enum Frame {
    Group,
    Unary(UnaryOp),
    Binary(Parsed, BinaryOp),
    Items(Kind, Vec<Parsed>),
}

impl Kind {
    fn closing(&self) -> TokenKind {
        match self {
            Self::Array => TokenKind::RightBracket,
            Self::Call(_) => TokenKind::RightParen,
        }
    }
}

struct Parser<'a> {
    functions: &'a Functions,
    tokens: Vec<Token>,
    current: usize,
    frames: Vec<Frame>,
    nesting: usize,
    max_depth: usize,
    tree: Tree,
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token>, limits: &Compile, functions: &'a Functions) -> Self {
        let max_depth = limits.max_expression_depth.min(MAX_DEPTH);
        Self {
            functions,
            tokens,
            current: 0,
            frames: Vec::new(),
            nesting: 0,
            max_depth,
            tree: Tree::new(limits.max_expression_nodes, max_depth),
        }
    }

    fn parse(&mut self) -> Result<Expr, Error> {
        'operand: loop {
            let mut value = self.operand()?;
            loop {
                if let Some(op) = binary(&self.peek().kind)
                    && self.binds_first(op)
                {
                    self.advance();
                    if op == BinaryOp::NotIn {
                        self.consume(&TokenKind::In, "expected `in` after `not`")?;
                    }
                    self.frames.push(Frame::Binary(value, op));
                    continue 'operand;
                }

                match self.frames.pop() {
                    None => {
                        self.expect_eof()?;
                        return Ok(value.expr);
                    }
                    Some(Frame::Binary(left, op)) => {
                        value = self.tree.binary(left, op, value)?;
                        continue;
                    }
                    Some(Frame::Unary(op)) => value = self.tree.unary(op, value)?,
                    Some(Frame::Group) => {
                        self.consume(&TokenKind::RightParen, "expected `)` after expression")?;
                    }
                    Some(Frame::Items(kind, mut items)) => {
                        items.push(value);
                        if !self.matches(&kind.closing()) {
                            self.consume(&TokenKind::Comma, "expected `,` between items")?;
                            self.frames.push(Frame::Items(kind, items));
                            continue 'operand;
                        }
                        value = self.tree.collection(kind, items)?;
                    }
                }
                self.nesting -= 1;
            }
        }
    }

    // Prefix operators bind tightest. Equal-precedence binary operators
    // reduce from the left. Delimiters start a fresh expression.
    fn binds_first(&self, next: BinaryOp) -> bool {
        match self.frames.last() {
            Some(Frame::Unary(_)) => false,
            Some(Frame::Binary(_, pending)) => precedence(next) > precedence(*pending),
            Some(Frame::Group | Frame::Items(..)) | None => true,
        }
    }

    fn operand(&mut self) -> Result<Parsed, Error> {
        loop {
            let frame = match self.advance().kind {
                TokenKind::String(value) => {
                    return self.tree.leaf(Expr::Literal(Value::String(value)));
                }
                TokenKind::Number(value) => {
                    return self.tree.leaf(Expr::Literal(Value::Number(value)));
                }
                TokenKind::Bool(value) => return self.tree.leaf(Expr::Literal(Value::Bool(value))),
                TokenKind::Null => return self.tree.leaf(Expr::Literal(Value::Null)),
                TokenKind::Identifier(root) => {
                    let path = self.path(root)?;
                    if !self.matches(&TokenKind::LeftParen) {
                        return self.tree.leaf(Expr::Path(path));
                    }
                    Frame::Items(Kind::Call(self.function(path)?), Vec::new())
                }
                TokenKind::LeftBracket => Frame::Items(Kind::Array, Vec::new()),
                TokenKind::LeftParen => Frame::Group,
                TokenKind::Bang => Frame::Unary(UnaryOp::Not),
                TokenKind::Minus => Frame::Unary(UnaryOp::Neg),
                other => return Err(parse_error(format!("expected expression, found {other:?}"))),
            };
            if self.nesting >= self.max_depth {
                return Err(resource_limit_error(
                    "expression parser nesting",
                    self.max_depth,
                    self.nesting + 1,
                ));
            }
            match frame {
                Frame::Items(kind, items) if self.matches(&kind.closing()) => {
                    return self.tree.collection(kind, items);
                }
                _ => {
                    self.nesting += 1;
                    self.frames.push(frame);
                }
            }
        }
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

fn parse_error(message: impl Into<String>) -> Error {
    Error::new(Code::ExpressionParse, message)
}
