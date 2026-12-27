use std::collections::BTreeMap;

use crate::json::record;

record! {
    /// A selected rule and its named fact references.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Matched {
        pub rule_id: String,
        /// Names are unique within this record and serialize in sorted order.
        #[serde(deserialize_with = "super::bindings::read")]
        pub bindings: BTreeMap<String, FactRef>,
    }
}

record! {
    /// The type and ID of a bound fact.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct FactRef {
        #[serde(rename = "type")]
        pub fact_type: String,
        pub id: String,
    }
}
