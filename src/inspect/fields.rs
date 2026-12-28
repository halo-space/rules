use std::collections::HashMap;

/// Host declarations for a fact's data or a nested object. Closed by default.
///
/// ```
/// use rules::{Compiler, inspect::{Fields, Type}};
///
/// let item = Fields::from([("price", Type::Number)]);
/// let compiler = Compiler::new().with_fields("order", [
///     ("hold", Type::Bool.optional()),
///     ("items", Type::Object(item).array()),
///     ("extra", Type::Object(Fields::default().open())),
/// ]);
/// ```
///
/// The host validates actual data. These declarations only check rule expressions.
#[derive(Clone, Debug, Default)]
pub struct Fields {
    entries: HashMap<String, Type>,
    open: bool,
}

impl Fields {
    /// Allow additional keys while checking the declared ones.
    #[must_use]
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }

    pub(super) fn get(&self, key: &str) -> Option<&Type> {
        self.entries.get(key).or(self.open.then_some(&Type::Any))
    }
}

impl<K: Into<String>> FromIterator<(K, Type)> for Fields {
    fn from_iter<T: IntoIterator<Item = (K, Type)>>(entries: T) -> Self {
        Self {
            entries: entries.into_iter().map(|(k, v)| (k.into(), v)).collect(),
            open: false,
        }
    }
}

impl<K: Into<String>, const N: usize> From<[(K, Type); N]> for Fields {
    fn from(entries: [(K, Type); N]) -> Self {
        entries.into_iter().collect()
    }
}

/// The JSON shape of a field when present.
#[derive(Clone, Debug)]
pub enum Type {
    /// This key is known but its contents are dynamic.
    Any,
    Null,
    Bool,
    Number,
    String,
    Object(Fields),
    Array(Box<Self>),
    /// The field can be absent. Reading a missing path still yields JSON null.
    Optional(Box<Self>),
}

impl Type {
    /// An array with this item type. Index bounds are checked at runtime.
    #[must_use]
    pub fn array(self) -> Self {
        Self::Array(Box::new(self))
    }

    /// Permit a missing field while checking its declared type on access.
    #[must_use]
    pub fn optional(self) -> Self {
        Self::Optional(Box::new(self))
    }
}
