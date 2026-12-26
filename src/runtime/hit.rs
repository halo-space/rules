use super::bindings::Row;

/// The immutable rule outlives matching, selection and action dispatch.
#[derive(Debug)]
pub(super) struct Hit<'a> {
    pub rule: &'a crate::model::compiled::Rule,
    pub bindings: Row<'a>,
}
