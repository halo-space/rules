use std::fmt::Display;

use serde_json::Value;

use super::{Hint, Kind, Scope, Shape, conflict};
use crate::Error;
use crate::error::Code;
use crate::expression::{Path, Segment};
use crate::model::compiled::{Step, Target};

enum Part<'a> {
    Key(&'a str),
    Index(usize),
}

impl<'a> Scope<'a> {
    pub(super) fn read(&self, path: &Path) -> Result<Hint<'a>, Error> {
        let mut hint = self
            .names
            .get(path.root.as_str())
            .copied()
            .unwrap_or_else(|| payload(self.payloads.get(&path.root)));
        for segment in &path.fields {
            let part = match segment {
                Segment::Field(key) | Segment::Key(key) => Part::Key(key),
                Segment::Index(index) => Part::Index(*index),
            };
            hint = self.step(hint, part, path, Code::UnknownExpressionReference)?;
        }
        Ok(hint)
    }

    pub(super) fn target(&self, target: &Target) -> Result<Hint<'a>, Error> {
        let Some(Hint {
            shape: Shape::Fact(data),
            ..
        }) = self.names.get(target.binding.as_str())
        else {
            return Ok(Hint::plain(Kind::Unknown));
        };
        // Target steps already omit the optional leading data segment.
        let mut hint = Hint::new(Shape::Object(data));
        for step in &target.steps {
            let part = match step {
                Step::Field(key) => Part::Key(key),
                Step::Index(index) => Part::Index(*index),
            };
            hint = self.step(hint, part, &target.path, Code::ActionTargetNotFound)?;
        }
        Ok(hint)
    }

    fn step(
        &self,
        hint: Hint<'a>,
        part: Part<'_>,
        path: &dyn Display,
        unknown: Code,
    ) -> Result<Hint<'a>, Error> {
        let mut child = match (hint.shape, part) {
            (Shape::Fact(_), Part::Key("id" | "type")) => Hint::plain(Kind::String),
            (Shape::Fact(data), Part::Key("data")) => Hint::new(Shape::Object(data)),
            (Shape::Fact(data) | Shape::Object(data), Part::Key(key)) => {
                let field = data.get(key).ok_or_else(|| {
                    Error::new(unknown, format!("unknown field `{key}` in `{path}`"))
                })?;
                Hint::declared(field)
            }
            (
                Shape::List {
                    slot: Some(slot), ..
                },
                Part::Index(i),
            ) => self.lists[slot]
                .get(i)
                .copied()
                .unwrap_or(Hint::plain(Kind::Unknown)),
            (Shape::Array(_) | Shape::List { slot: None, .. }, Part::Index(_)) => {
                let mut item = hint.item();
                // No length guarantee. A missing item reads as null.
                item.optional = true;
                item
            }
            (Shape::Payload(Value::Object(map)), Part::Key(key)) => payload(map.get(key)),
            (Shape::Payload(Value::Array(values)), Part::Index(i)) => payload(values.get(i)),
            (Shape::Plain(Kind::Object), Part::Key(_))
            | (Shape::Plain(Kind::Array), Part::Index(_))
            | (Shape::Plain(Kind::Unknown), _) => Hint::plain(Kind::Unknown),
            (_, part) => {
                let expected = match part {
                    Part::Key(_) => "object",
                    Part::Index(_) => "array",
                };
                return Err(conflict(format!(
                    "path `{path}` requires {expected}, found {}",
                    hint.kind().name()
                )));
            }
        };
        child.optional |= hint.optional;
        Ok(child)
    }
}

fn payload(value: Option<&Value>) -> Hint<'_> {
    value.map_or(Hint::plain(Kind::Unknown), |value| {
        Hint::new(Shape::Payload(value))
    })
}
