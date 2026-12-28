use super::Compiler;
use crate::error::Code;
use crate::expression::{Segment, parse_path};
use crate::limits::Compile;
use crate::model::compiled::{Step, Target};
use crate::{Error, Mode};

impl Compiler {
    /// Checks an assignment path against (binding name, mode) declarations.
    /// Only [`Mode::One`] supplies a writable fact. Use [`Self::validate`] for
    /// declaration uniqueness, field schemas, expressions and action counts.
    ///
    /// # Errors
    ///
    /// Returns an invalid target or expression limit error without rule coordinates.
    pub fn validate_target<'a>(
        &self,
        source: &str,
        bindings: impl IntoIterator<Item = (&'a str, Mode)>,
    ) -> Result<(), Error> {
        let writable = |root: &str| {
            bindings
                .into_iter()
                .any(|(name, mode)| mode.binds() && name == root)
        };
        parse(source, writable, &self.limits.compile).map(drop)
    }
}

pub(super) fn parse(
    source: &str,
    writable: impl FnOnce(&str) -> bool,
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
    if !writable(&path.root) || path.optional.contains(&true) {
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
