use serde_json::Value;

#[derive(Debug, Clone)]
pub(crate) struct Typed {
    pub schema_version: String,
    pub id: String,
    pub version: Option<String>,
    pub mode: String,
    pub hit_policy: String,
    pub rules: Vec<TypedRule>,
}

#[derive(Debug, Clone)]
pub(crate) struct TypedRule {
    pub id: String,
    pub name: Option<String>,
    pub salience: i32,
    pub sequence: usize,
    pub when: Vec<Value>,
    pub then: Vec<Value>,
}
