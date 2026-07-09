use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Raw {
    pub schema_version: String,
    pub id: String,
    pub version: Option<String>,
    pub mode: Option<String>,
    pub hit_policy: Option<String>,
    #[serde(default)]
    pub rules: Vec<RawRule>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawRule {
    pub id: String,
    pub name: Option<String>,
    pub salience: Option<i32>,
    pub when: Option<Vec<Value>>,
    pub then: Option<Vec<Value>>,
}
