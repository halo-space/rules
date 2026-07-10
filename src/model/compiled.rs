use serde_json::Value;

use crate::expression::Expr;

#[derive(Debug, Clone)]
pub(crate) struct Compiled {
    pub id: String,
    pub version: Option<String>,
    pub hit_policy: HitPolicy,
    pub rules: Vec<CompiledRule>,
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledRule {
    pub id: String,
    pub salience: i32,
    pub sequence: usize,
    pub when: Vec<CompiledPattern>,
    pub actions: Vec<CompiledAction>,
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledPattern {
    pub fact_type: String,
    pub binding: String,
    pub cardinality: Cardinality,
    pub where_expr: Option<Expr>,
}

#[derive(Debug, Clone)]
pub(crate) enum CompiledAction {
    Assign {
        target: String,
        value: Expr,
    },
    Event {
        event: String,
        payload: Option<Template>,
    },
    Invoke {
        name: String,
        args: Option<Template>,
    },
}

#[derive(Debug, Clone)]
pub(crate) enum Template {
    Value(Value),
    Expression(Expr),
    Interpolation(Vec<TemplatePart>),
    Array(Vec<Template>),
    Object(Vec<(String, Template)>),
}

#[derive(Debug, Clone)]
pub(crate) enum TemplatePart {
    Text(String),
    Expression(Expr),
}

pub(crate) use super::typed::{Cardinality, HitPolicy};
