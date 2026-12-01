use serde_json::Value;

use crate::expression::Expr;

use super::{Cardinality, HitPolicy};

#[derive(Debug, Clone)]
pub(crate) struct Compiled {
    pub id: String,
    pub version: Option<String>,
    pub hit_policy: HitPolicy,
    pub payloads: Vec<Payload>,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone)]
pub(crate) struct Payload {
    pub name: String,
    pub type_name: Option<String>,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub(crate) struct Rule {
    pub id: String,
    pub salience: i32,
    pub sequence: usize,
    pub when: Vec<Pattern>,
    pub actions: Vec<Action>,
    pub vars: Vec<Var>,
}

#[derive(Debug, Clone)]
pub(crate) struct Var {
    pub name: String,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub(crate) struct Pattern {
    pub fact_type: String,
    pub binding: String,
    pub cardinality: Cardinality,
    pub condition: Option<Condition>,
}

#[derive(Debug, Clone)]
pub(crate) struct Condition {
    pub predicates: Vec<Predicate>,
    pub lookups: Vec<Lookup>,
}

#[derive(Debug, Clone)]
pub(crate) enum Predicate {
    Alpha(Expr),
    Join(Expr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Lookup {
    pub current: Vec<String>,
    pub binding: String,
    pub previous: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) enum Action {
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
