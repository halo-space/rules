use std::fmt;

/// A structural error from [`Fact::try_from`](crate::Fact::try_from).
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Shape {
    /// The record itself is not an object.
    Object,
    /// A required member is absent.
    Missing(&'static str),
    /// A type or ID is not a string.
    Text(&'static str),
    /// An unexpected member is present.
    Extra(String),
}

impl Shape {
    /// Literal member name, without escaping for a particular path syntax.
    #[must_use]
    pub fn field(&self) -> Option<&str> {
        match self {
            Self::Object => None,
            Self::Missing(name) | Self::Text(name) => Some(name),
            Self::Extra(name) => Some(name),
        }
    }

    /// A diagnostic without the member name or rejected value.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        match self {
            Self::Object => "expected a Fact object",
            Self::Missing(_) => "missing Fact field",
            Self::Text(_) => "expected a string",
            Self::Extra(_) => "unexpected Fact field",
        }
    }
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())?;
        if let Some(field) = self.field() {
            write!(f, " `{field}`")?;
        }
        Ok(())
    }
}

impl std::error::Error for Shape {}
