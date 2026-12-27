use serde_json::Value;

use crate::json::record;

record! {
    /// A rendered event emitted by a rule.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Event {
        /// The rule that emitted this event.
        pub rule_id: String,
        pub name: String,
        /// The root must be an object. Its members can contain any JSON value.
        #[serde(deserialize_with = "crate::json::object")]
        pub payload: Value,
    }
}
