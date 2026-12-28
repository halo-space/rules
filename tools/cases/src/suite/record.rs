//! Consume known keys once. Missing assertions and explicit null are distinct.
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::Result;

pub(super) struct Record {
    pub path: String,
    fields: Map<String, Value>,
}

impl Record {
    pub fn new(path: String, value: Value) -> Result<Self> {
        let Value::Object(fields) = value else {
            return Err(format!("{path}: expected an object").into());
        };
        Ok(Self { path, fields })
    }

    pub fn take(&mut self, key: &str) -> Result<Value> {
        self.fields
            .remove(key)
            .ok_or_else(|| format!("{}.{}: missing field", self.path, key).into())
    }

    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.fields.get(key)
    }

    pub fn has(&self, key: &str) -> bool {
        self.fields.contains_key(key)
    }

    pub fn child(&mut self, key: &str) -> Result<Self> {
        Self::new(format!("{}.{key}", self.path), self.take(key)?)
    }

    pub fn each<T>(&mut self, key: &str, parse: impl Fn(Self) -> Result<T>) -> Result<Vec<T>> {
        let Value::Array(items) = self.take(key)? else {
            return Err(format!("{}.{key}: expected an array", self.path).into());
        };
        items
            .into_iter()
            .enumerate()
            .map(|(index, value)| parse(Self::new(format!("{}.{key}[{index}]", self.path), value)?))
            .collect()
    }

    pub fn read<T: DeserializeOwned>(&mut self, key: &str) -> Result<T> {
        let value = self.take(key)?;
        serde_path_to_error::deserialize(value).map_err(|error| {
            let tail = error.path().to_string();
            let sep = if tail.starts_with('[') || tail == "." {
                ""
            } else {
                "."
            };
            let tail = if tail == "." { "" } else { &tail };
            format!("{}.{key}{sep}{tail}: {}", self.path, error.inner()).into()
        })
    }

    pub fn optional<T: DeserializeOwned>(&mut self, key: &str) -> Result<Option<T>> {
        self.has(key).then(|| self.read(key)).transpose()
    }

    pub fn finish(self) -> Result<()> {
        if let Some(key) = self.fields.keys().next() {
            return Err(format!("{}.{key}: unknown field", self.path).into());
        }
        Ok(())
    }
}
