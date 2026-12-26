use serde_json::Value;

use super::Functions;
use super::ast::{BinaryOp, Expr, Path, Segment, UnaryOp};
use super::lexer::{Token, TokenKind, lex};
use crate::Error;
use crate::error::Code;
use crate::limits::{Compile, resource_limit_error};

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
    let path = parser.parse_path(root)?;
    parser.expect_eof()?;
    Ok(path)
}

struct Parsed {
    expr: Expr,
    depth: usize,
}

struct Parser<'a> {
    functions: &'a Functions,
    tokens: Vec<Token>,
    current: usize,
    nesting: usize,
    nodes: usize,
    max_depth: usize,
    max_nodes: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token>, limits: &Compile, functions: &'a Functions) -> Self {
        Self {
            functions,
            tokens,
            current: 0,
            nesting: 0,
            nodes: 0,
            max_depth: limits.max_expression_depth,
            max_nodes: limits.max_expression_nodes,
        }
    }

    fn parse(&mut self) -> Result<Expr, Error> {
        let parsed = self.parse_or()?;
        self.expect_eof()?;
        Ok(parsed.expr)
    }

    fn parse_or(&mut self) -> Result<Parsed, Error> {
        let mut parsed = self.parse_and()?;

        while self.matches(&TokenKind::OrOr) {
            let right = self.parse_and()?;
            parsed = self.binary(parsed, BinaryOp::Or, right)?;
        }

        Ok(parsed)
    }

    fn parse_and(&mut self) -> Result<Parsed, Error> {
        let mut parsed = self.parse_equality()?;

        while self.matches(&TokenKind::AndAnd) {
            let right = self.parse_equality()?;
            parsed = self.binary(parsed, BinaryOp::And, right)?;
        }

        Ok(parsed)
    }

    fn parse_equality(&mut self) -> Result<Parsed, Error> {
        let mut parsed = self.parse_comparison()?;

        loop {
            let op = if self.matches(&TokenKind::EqEq) {
                Some(BinaryOp::Eq)
            } else if self.matches(&TokenKind::NotEq) {
                Some(BinaryOp::Ne)
            } else if self.matches(&TokenKind::In) {
                Some(BinaryOp::In)
            } else if self.matches(&TokenKind::Not) {
                self.consume(&TokenKind::In, "expected `in` after `not`")?;
                Some(BinaryOp::NotIn)
            } else {
                None
            };

            if let Some(op) = op {
                let right = self.parse_comparison()?;
                parsed = self.binary(parsed, op, right)?;
            } else {
                break;
            }
        }

        Ok(parsed)
    }

    fn parse_comparison(&mut self) -> Result<Parsed, Error> {
        let mut parsed = self.parse_additive()?;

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
                let right = self.parse_additive()?;
                parsed = self.binary(parsed, op, right)?;
            } else {
                break;
            }
        }

        Ok(parsed)
    }

    fn parse_additive(&mut self) -> Result<Parsed, Error> {
        let mut parsed = self.parse_multiplicative()?;

        loop {
            let op = if self.matches(&TokenKind::Plus) {
                Some(BinaryOp::Add)
            } else if self.matches(&TokenKind::Minus) {
                Some(BinaryOp::Sub)
            } else {
                None
            };

            if let Some(op) = op {
                let right = self.parse_multiplicative()?;
                parsed = self.binary(parsed, op, right)?;
            } else {
                break;
            }
        }

        Ok(parsed)
    }

    fn parse_multiplicative(&mut self) -> Result<Parsed, Error> {
        let mut parsed = self.parse_unary()?;

        loop {
            let op = if self.matches(&TokenKind::Star) {
                Some(BinaryOp::Mul)
            } else if self.matches(&TokenKind::Slash) {
                Some(BinaryOp::Div)
            } else if self.matches(&TokenKind::Percent) {
                Some(BinaryOp::Rem)
            } else {
                None
            };

            if let Some(op) = op {
                let right = self.parse_unary()?;
                parsed = self.binary(parsed, op, right)?;
            } else {
                break;
            }
        }

        Ok(parsed)
    }

    fn parse_unary(&mut self) -> Result<Parsed, Error> {
        if self.matches(&TokenKind::Bang) {
            let parsed = self.nested(Parser::parse_unary)?;
            return self.unary(UnaryOp::Not, parsed);
        }
        if self.matches(&TokenKind::Minus) {
            let parsed = self.nested(Parser::parse_unary)?;
            if let Expr::Literal(Value::Number(number)) = &parsed.expr
                && number.as_u64().is_some_and(|n| n > i64::MIN.unsigned_abs())
            {
                return Err(parse_error("integer literal is outside JSON range"));
            }
            return self.unary(UnaryOp::Neg, parsed);
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Parsed, Error> {
        match self.advance().kind {
            TokenKind::String(value) => self.leaf(Expr::Literal(Value::String(value))),
            TokenKind::Number(value) => self.leaf(Expr::Literal(Value::Number(value))),
            TokenKind::Bool(value) => self.leaf(Expr::Literal(Value::Bool(value))),
            TokenKind::Null => self.leaf(Expr::Literal(Value::Null)),
            TokenKind::Identifier(root) => self.parse_path_or_call(root),
            TokenKind::LeftBracket => {
                let items = self.nested(|parser| parser.parse_items(&TokenKind::RightBracket))?;
                self.collection(items, Expr::Array)
            }
            TokenKind::LeftParen => {
                let parsed = self.nested(Parser::parse_or)?;
                self.consume(&TokenKind::RightParen, "expected `)` after expression")?;
                Ok(parsed)
            }
            other => Err(parse_error(format!("expected expression, found {other:?}"))),
        }
    }

    fn parse_path(&mut self, root: String) -> Result<Path, Error> {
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

    fn parse_path_or_call(&mut self, root: String) -> Result<Parsed, Error> {
        let path = self.parse_path(root)?;
        if self.matches(&TokenKind::LeftParen) {
            let Path {
                root,
                fields,
                optional,
            } = path;
            if fields.iter().any(|s| !matches!(s, Segment::Field(_)))
                || optional.iter().any(|safe| *safe)
            {
                return Err(parse_error(
                    "function names cannot contain optional or index access",
                ));
            }
            let name = std::iter::once(root)
                .chain(fields.iter().map(|field| match field {
                    Segment::Field(field) => field.clone(),
                    Segment::Index(_) | Segment::Key(_) => unreachable!(),
                }))
                .collect::<Vec<_>>()
                .join(".");
            let function = self
                .functions
                .resolve(&name)
                .ok_or_else(|| parse_error(format!("unknown function `{name}`")))?;
            let args = self.nested(|parser| parser.parse_items(&TokenKind::RightParen))?;
            if args.len() != function.arity() {
                return Err(parse_error(format!(
                    "function `{name}` expects {} arguments, got {}",
                    function.arity(),
                    args.len()
                )));
            }
            return self.collection(args, |args| Expr::Call { function, args });
        }

        self.leaf(Expr::Path(path))
    }

    fn parse_items(&mut self, closing: &TokenKind) -> Result<Vec<Parsed>, Error> {
        let mut items = Vec::new();
        if self.matches(closing) {
            return Ok(items);
        }

        loop {
            items.push(self.parse_or()?);
            if self.matches(closing) {
                return Ok(items);
            }
            self.consume(&TokenKind::Comma, "expected `,` between items")?;
        }
    }

    fn leaf(&mut self, expr: Expr) -> Result<Parsed, Error> {
        self.node(expr, 1)
    }

    fn unary(&mut self, op: UnaryOp, parsed: Parsed) -> Result<Parsed, Error> {
        let depth = next_depth(parsed.depth)?;
        self.node(
            Expr::Unary {
                op,
                expr: Box::new(parsed.expr),
            },
            depth,
        )
    }

    fn binary(&mut self, left: Parsed, op: BinaryOp, right: Parsed) -> Result<Parsed, Error> {
        let depth = next_depth(left.depth.max(right.depth))?;
        self.node(
            Expr::Binary {
                left: Box::new(left.expr),
                op,
                right: Box::new(right.expr),
            },
            depth,
        )
    }

    fn collection(
        &mut self,
        items: Vec<Parsed>,
        build: impl FnOnce(Vec<Expr>) -> Expr,
    ) -> Result<Parsed, Error> {
        let child_depth = items.iter().map(|item| item.depth).max().unwrap_or(0);
        let depth = next_depth(child_depth)?;
        let items = items.into_iter().map(|item| item.expr).collect();
        self.node(build(items), depth)
    }

    fn node(&mut self, expr: Expr, depth: usize) -> Result<Parsed, Error> {
        let attempted = self.nodes.checked_add(1).ok_or_else(|| {
            resource_limit_error("expression AST nodes", self.max_nodes, usize::MAX)
        })?;
        if attempted > self.max_nodes {
            return Err(resource_limit_error(
                "expression AST nodes",
                self.max_nodes,
                attempted,
            ));
        }
        if depth > self.max_depth {
            return Err(resource_limit_error(
                "expression AST depth",
                self.max_depth,
                depth,
            ));
        }
        self.nodes = attempted;
        Ok(Parsed { expr, depth })
    }

    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Result<T, Error>) -> Result<T, Error> {
        let attempted = self.nesting.checked_add(1).ok_or_else(|| {
            resource_limit_error("expression parser nesting", self.max_depth, usize::MAX)
        })?;
        if attempted > self.max_depth {
            return Err(resource_limit_error(
                "expression parser nesting",
                self.max_depth,
                attempted,
            ));
        }

        self.nesting = attempted;
        let result = parse(self);
        self.nesting -= 1;
        result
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

fn next_depth(depth: usize) -> Result<usize, Error> {
    depth.checked_add(1).ok_or_else(|| {
        Error::new(
            Code::ResourceLimitExceeded,
            "expression AST depth cannot be represented",
        )
    })
}

fn parse_error(message: impl Into<String>) -> Error {
    Error::new(Code::ExpressionParse, message)
}
