use super::{Scope, conflict};
use crate::Error;
use crate::error::{Path, Phase};
use crate::model::compiled::{Action, Fields, Template, TemplatePart};

impl Scope<'_> {
    pub(super) fn action(
        &mut self,
        action: &Action,
        rule: usize,
        index: usize,
    ) -> Result<(), Error> {
        let at = |name| Path::Action(rule, index, name);
        match action {
            Action::Assign { target, value } => {
                let expected = self
                    .target(target)
                    .map_err(|error| at("target").locate(error, Phase::Compile))?;
                let mismatch = self
                    .assignment(expected, value)
                    .map_err(|error| at("value").locate(error, Phase::Compile))?;
                if let Some((expected, actual)) = mismatch {
                    return Err(at("value").locate(
                        conflict(format!(
                            "assignment to `{}` expects {}, found {}",
                            target.path,
                            expected.name(),
                            actual.name()
                        )),
                        Phase::Compile,
                    ));
                }
                Ok(())
            }
            Action::Event { payload, .. } => self.fields(payload, &at("payload")),
            Action::Invoke { args, .. } => self.fields(args, &at("args")),
        }
    }

    fn fields(&self, fields: &Fields, path: &Path<'_>) -> Result<(), Error> {
        for (key, template) in fields {
            self.template(template, &Path::Key(path, key))?;
        }
        Ok(())
    }

    fn template(&self, template: &Template, path: &Path<'_>) -> Result<(), Error> {
        let check = |expr| {
            self.expr(expr)
                .map_err(|error| path.locate(error, Phase::Compile))
        };
        match template {
            Template::Value(_) => {}
            Template::Expression(expr) => {
                check(expr)?;
            }
            Template::Interpolation(parts) => {
                for part in parts {
                    if let TemplatePart::Expression(expr) = part {
                        check(expr)?;
                    }
                }
            }
            Template::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    self.template(item, &Path::Index(path, index))?;
                }
            }
            Template::Object(fields) => self.fields(fields, path)?,
        }
        Ok(())
    }
}
