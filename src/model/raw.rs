use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::schema::Version;

pub(crate) fn non_null<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Raw {
    #[serde(rename = "schemaVersion")]
    pub schema: Version,
    pub id: String,
    #[serde(default, deserialize_with = "non_null")]
    pub version: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub mode: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub policy: Option<String>,
    #[serde(default)]
    pub imports: Vec<Value>,
    #[serde(default)]
    pub payloads: Vec<Payload>,
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Payload {
    pub name: String,
    #[serde(rename = "type")]
    #[serde(default, deserialize_with = "non_null")]
    pub type_name: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub value: Option<Value>,
    #[serde(default, deserialize_with = "non_null")]
    pub expression: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Rule {
    pub id: String,
    #[serde(default, deserialize_with = "non_null")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub enabled: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub rank: Option<i32>,
    pub agenda_group: Option<String>,
    pub activation_group: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub no_loop: Option<bool>,
    #[serde(default)]
    pub vars: Vec<Var>,
    pub when: Vec<Value>,
    pub then: Vec<Value>,
    #[serde(default)]
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Var {
    pub name: String,
    pub expression: String,
}
