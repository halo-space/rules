use serde_json::Value;

use super::{Cardinality, HitPolicy};

#[derive(Debug, Clone)]
pub(crate) struct Typed {
    pub id: String,
    pub version: Option<String>,
    pub hit_policy: HitPolicy,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone)]
pub(crate) struct Rule {
    pub id: String,
    pub enabled: bool,
    pub salience: i32,
    pub sequence: usize,
    pub when: Vec<Pattern>,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone)]
pub(crate) struct Pattern {
    pub fact_type: String,
    pub binding: String,
    pub cardinality: Cardinality,
    pub where_expr: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) enum Action {
    Assign {
        target: String,
        value: String,
    },
    Event {
        name: String,
        payload: Option<Value>,
    },
    Invoke {
        name: String,
        args: Option<Value>,
    },
}
