mod analysis;
mod arithmetic;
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
pub(crate) mod number;
mod operand;
mod parser;
mod path;
mod scope;
mod slots;
mod value;

#[cfg(test)]
mod equality_tests;
#[cfg(test)]
mod tests;

pub(crate) use analysis::{equality_paths, references, split_conjunction, visit};
pub(crate) use ast::{BinaryOp, Builtin, Expr, Path, Segment, UnaryOp};
pub(crate) use bounds::Bounds;
pub(crate) use budget::Budget;
pub(crate) use eval::{evaluate, operand};
pub(crate) use function::{Function, Functions};
pub(crate) use operand::Operand;
pub(crate) use scope::Scope;
pub(crate) use value::type_name;

pub(crate) use parser::{parse, path as parse_path};

pub(crate) fn is_identifier(value: &str) -> bool {
    lexer::is_identifier(value)
}
