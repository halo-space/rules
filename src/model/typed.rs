use serde_json::Value;

#[derive(Debug, Clone)]
pub(crate) struct Typed {
    pub id: String,
    pub version: Option<String>,
    pub hit_policy: HitPolicy,
    pub rules: Vec<TypedRule>,
}

#[derive(Debug, Clone)]
pub(crate) struct TypedRule {
    pub id: String,
    pub enabled: bool,
    pub salience: i32,
    pub sequence: usize,
    pub when: Vec<TypedPattern>,
    pub actions: Vec<TypedAction>,
}

#[derive(Debug, Clone)]
pub(crate) struct TypedPattern {
    pub fact_type: String,
    pub binding: String,
    pub cardinality: Cardinality,
    pub where_expr: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) enum TypedAction {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cardinality {
    One,
    Exists,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HitPolicy {
    All,
    First,
    Priority,
    Unique,
}
