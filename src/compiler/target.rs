use std::collections::HashSet;

use crate::Error;
use crate::error::Code;
use crate::expression::{Segment, parse_path};
use crate::limits::Compile;
use crate::model::compiled::{Step, Target};

pub(super) fn parse(
    source: &str,
    bindings: &HashSet<&str>,
    limits: &Compile,
) -> Result<Target, Error> {
    let invalid = || {
        Error::new(
            Code::ActionTargetNotFound,
            format!("invalid assign target `{source}`"),
        )
    };
    let path = parse_path(source, limits).map_err(|error| {
        if error.code() == Code::ResourceLimitExceeded {
            error
        } else {
            invalid()
        }
    })?;
    if !bindings.contains(path.root.as_str()) || path.optional.contains(&true) {
        return Err(invalid());
    }

    let mut steps = Vec::with_capacity(path.fields.len());
    for (index, field) in path.fields.into_iter().enumerate() {
        match field {
            Segment::Field(name) | Segment::Key(name) => {
                if index == 0 {
                    match name.as_str() {
                        "id" | "type" => return Err(invalid()),
                        "data" => continue,
                        _ => {}
                    }
                }
                steps.push(Step::Field(name));
            }
            Segment::Index(_) if steps.is_empty() => return Err(invalid()),
            Segment::Index(index) => steps.push(Step::Index(index)),
        }
    }
    if steps.is_empty() {
        return Err(invalid());
    }
    Ok(Target {
        binding: path.root,
        path: source.to_owned(),
        steps,
    })
}
