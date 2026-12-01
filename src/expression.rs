mod analysis;
mod ast;
mod builtins;
mod equality;
mod eval;
mod lexer;
mod number;
mod parser;
mod value;

#[cfg(test)]
mod equality_tests;
#[cfg(test)]
mod number_tests;
#[cfg(test)]
mod tests;

pub(crate) use analysis::{equality_paths, references, split_conjunction};
pub(crate) use ast::{Expr, Segment};
pub(crate) use eval::{Scope, evaluate};
pub(crate) use number::{NumberKey, number_key};

pub(crate) fn parse(input: &str, limits: &crate::Limits) -> Result<Expr, crate::Error> {
    parser::parse(input, limits)
}

pub(crate) fn is_identifier(value: &str) -> bool {
    lexer::is_identifier(value)
}
