pub(crate) mod schema;

use serde::{Deserialize, de::IgnoredAny};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Definition {
    pub id: String,
    pub entry: String,
    #[serde(default)]
    pub strict: bool,
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub edges: Vec<Edge>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Node {
    pub id: String,
    pub kind: String,
    // The factory borrows its normalized config directly from the graph.
    #[serde(default, rename = "config")]
    _config: IgnoredAny,
    #[serde(default)]
    pub unhandled: Vec<String>,
    #[serde(default, deserialize_with = "sources")]
    pub join: Option<Vec<String>>,
}

fn sources<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<Vec<String>>, D::Error> {
    Vec::deserialize(input).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edge {
    pub from: String,
    pub to: String,
    pub route: String,
}
