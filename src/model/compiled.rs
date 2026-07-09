use serde_json::Value;

use crate::expression::Expr;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct Compiled {
    pub schema_version: String,
    pub id: String,
    pub version: Option<String>,
    pub mode: String,
    pub hit_policy: String,
    pub rules: Vec<CompiledRule>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct CompiledRule {
    pub id: String,
    pub name: Option<String>,
    pub salience: i32,
    pub sequence: usize,
    pub when: Vec<CompiledPattern>,
    pub actions: Vec<CompiledAction>,
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledPattern {
    pub fact_type: String,
    pub binding: String,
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
        payload: Option<Value>,
    },
    Invoke {
        name: String,
        args: Option<Value>,
    },
}
