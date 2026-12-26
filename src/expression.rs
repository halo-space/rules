mod analysis;
mod ast;
mod bounds;
mod budget;
mod builtins;
mod calls;
mod compare;
mod equality;
mod eval;
mod function;
mod items;
mod lexer;
mod number;
mod parser;
mod path;
mod scope;
mod value;

#[cfg(test)]
mod equality_tests;
#[cfg(test)]
mod number_tests;
#[cfg(test)]
mod tests;

pub(crate) use analysis::{equality_paths, references, split_conjunction, visit};
pub(crate) use ast::{Expr, Segment};
pub(crate) use bounds::Bounds;
pub(crate) use budget::Budget;
pub(crate) use eval::evaluate;
pub(crate) use function::Functions;
pub(crate) use number::{NumberKey, number_key};
pub(crate) use scope::Scope;
pub(crate) use value::type_name;

pub(crate) use parser::{parse, path as parse_path};

pub(crate) fn is_identifier(value: &str) -> bool {
    lexer::is_identifier(value)
}
