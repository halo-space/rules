use std::borrow::Cow;

use serde_json::Value;

use super::ast::{Path, Segment};
use super::bounds::Bounds;
use super::value::{eval_error, type_name};
use crate::Error;
use crate::Fact;

pub(super) enum Presence {
    Missing,
    Null,
    Present,
}

/// A borrowed path value. Fact identity fields need no temporary JSON string.
#[derive(Clone, Copy)]
pub(super) enum Node<'a> {
    Fact(&'a Fact),
    Text(&'a str),
    Json(&'a Value),
}

impl<'a> Node<'a> {
    pub(super) fn read(node: Option<Self>, bounds: Bounds) -> Result<Cow<'a, Value>, Error> {
        match node {
            Some(Self::Fact(fact)) => {
                // The envelope is a lower bound on the expanded root projection.
                bounds.child(&fact.data)?;
                let mut envelope = bounds.bytes;
                envelope.charge(fact)?;
                bounds.checked(project_fact(fact)).map(Cow::Owned)
            }
            Some(Self::Text(text)) => {
                bounds.text(text)?;
                Ok(Cow::Owned(Value::String(text.to_owned())))
            }
            Some(Self::Json(value)) => {
                bounds.check(value)?;
                Ok(Cow::Borrowed(value))
            }
            None => bounds.checked(Value::Null).map(Cow::Owned),
        }
    }

    pub(super) fn presence(self, path: &Path) -> Presence {
        match self.walk(path) {
            Ok(Some(Self::Json(Value::Null))) => Presence::Null,
            Ok(Some(_)) => Presence::Present,
            Ok(None) | Err(_) => Presence::Missing,
        }
    }

    pub(super) fn walk(mut self, path: &Path) -> Result<Option<Self>, Error> {
        for (index, segment) in path.fields.iter().enumerate() {
            self = match self.step(segment) {
                Ok(Some(next)) => next,
                Ok(None) => return Ok(None),
                Err(_) if path.optional.get(index) == Some(&true) => return Ok(None),
                Err(error) => return Err(error),
            };
        }
        Ok(Some(self))
    }

    fn step(self, segment: &Segment) -> Result<Option<Self>, Error> {
        let value = match self {
            Self::Fact(fact) => {
                if let Segment::Field(name) | Segment::Key(name) = segment {
                    match name.as_str() {
                        "id" => return Ok(Some(Self::Text(&fact.id))),
                        "type" => return Ok(Some(Self::Text(&fact.fact_type))),
                        "data" => return Ok(Some(Self::Json(&fact.data))),
                        _ => {}
                    }
                }
                &fact.data
            }
            Self::Text(_) => return Err(eval_error("cannot access path segment on string")),
            Self::Json(value) => value,
        };
        let child = match (value, segment) {
            (Value::Object(object), Segment::Field(key) | Segment::Key(key)) => object.get(key),
            (Value::Array(array), Segment::Index(index)) => array.get(*index),
            (Value::Null, _) => None,
            (Value::Object(_), Segment::Index(_)) => {
                return Err(eval_error("array index cannot be used on an object"));
            }
            (Value::Array(_), Segment::Field(key) | Segment::Key(key)) => {
                return Err(eval_error(format!("cannot access key `{key}` on array")));
            }
            (other, _) => {
                return Err(eval_error(format!(
                    "cannot access path segment on {}",
                    type_name(other)
                )));
            }
        };
        Ok(child.map(Self::Json))
    }
}

fn project_fact(fact: &Fact) -> Value {
    let mut object = fact.data.as_object().cloned().unwrap_or_default();
    object.insert("id".to_owned(), Value::String(fact.id.clone()));
    object.insert("type".to_owned(), Value::String(fact.fact_type.clone()));
    object.insert("data".to_owned(), fact.data.clone());
    Value::Object(object)
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.root)?;
        for (segment, safe) in self.fields.iter().zip(&self.optional) {
            if *safe {
                f.write_str("?")?;
            }
            match segment {
                Segment::Field(name) => write!(f, ".{name}")?,
                Segment::Index(index) => write!(f, "[{index}]")?,
                Segment::Key(key) => write!(f, "[{}]", Value::String(key.clone()))?,
            }
        }
        Ok(())
    }
}
