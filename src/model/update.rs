use serde_json::Value;

use crate::json::record;

record! {
    /// One field written by an `assign` action.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Update {
        pub fact_type: String,
        pub id: String,
        pub path: String,
        #[serde(deserialize_with = "crate::json::field")]
        pub value: Value,
    }
}
