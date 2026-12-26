use std::borrow::Cow;

use serde_json::Value;

use super::digest::Digest;
use crate::limits::Compile;

/// Hits borrow the definition. Only a miss needs a key that outlives it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Key<'a> {
    pub(super) rule_set_id: Cow<'a, str>,
    schema: Cow<'a, str>,
    pub(super) digest: Digest,
    limits: Compile,
}

impl<'a> Key<'a> {
    pub(super) fn new(value: &'a Value, digest: Digest, limits: Compile) -> Self {
        let field = |name: &str| value.get(name).and_then(Value::as_str).unwrap_or_default();
        Self {
            rule_set_id: Cow::Borrowed(field("id")),
            schema: Cow::Borrowed(field("schemaVersion")),
            digest,
            limits,
        }
    }

    pub(super) fn into_owned(self) -> Key<'static> {
        Key {
            rule_set_id: Cow::Owned(self.rule_set_id.into_owned()),
            schema: Cow::Owned(self.schema.into_owned()),
            digest: self.digest,
            limits: self.limits,
        }
    }
}
