//! One diagnostic per failed import, with the engine cause when available.
use rules::error::Info;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Error {
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    row: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    column: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<Box<Info>>,
}

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            row: None,
            column: None,
            path: None,
            source: None,
        }
    }

    pub fn row(mut self, row: usize) -> Self {
        self.row = Some(row);
        self
    }

    pub fn at(mut self, row: usize, column: usize) -> Self {
        self.row = Some(row);
        self.column = Some(column);
        self
    }

    pub fn path(mut self, path: String) -> Self {
        self.path = Some(path);
        self
    }
}

impl From<&rules::Error> for Error {
    fn from(error: &rules::Error) -> Self {
        Self {
            source: Some(Box::new(error.info())),
            path: error.path().map(str::to_owned),
            ..Self::new(error.message())
        }
    }
}

impl From<rules::Error> for Error {
    fn from(error: rules::Error) -> Self {
        Self::from(&error)
    }
}
