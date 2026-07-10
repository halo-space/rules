use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Raw {
    pub schema_version: String,
    pub id: String,
    pub version: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub mode: Option<String>,
    pub hit_policy: Option<String>,
    #[serde(default)]
    pub imports: Vec<Value>,
    #[serde(default)]
    pub globals: Vec<Value>,
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Rule {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub salience: Option<i32>,
    pub agenda_group: Option<String>,
    pub activation_group: Option<String>,
    pub no_loop: Option<bool>,
    #[serde(default)]
    pub local_params: Vec<Value>,
    pub when: Vec<Value>,
    pub then: Vec<Value>,
    #[serde(default)]
    pub metadata: Map<String, Value>,
}
