use std::collections::BTreeMap;

use serde_json::Value;

use super::FactRef;
use crate::json::record;

record! {
    /// A rendered `invoke` action awaiting dispatch by the host.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Command {
        pub name: String,
        /// The root must be an object. Its members can contain any JSON value.
        #[serde(deserialize_with = "crate::json::object")]
        pub args: Value,
        pub rule_id: String,
        /// Names are unique within this record and serialize in sorted order.
        #[serde(deserialize_with = "super::bindings::read")]
        pub bindings: BTreeMap<String, FactRef>,
    }
}
