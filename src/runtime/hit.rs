use super::memory::FactHandle;

pub(super) type Bindings<'a> = crate::model::Bindings<'a, FactHandle>;

/// The immutable rule outlives matching, selection and action dispatch.
#[derive(Debug)]
pub(super) struct Hit<'a> {
    pub rule: &'a crate::model::compiled::Rule,
    pub binding_sequence: usize,
    pub bindings: Bindings<'a>,
}
