use super::bindings::Row;

/// The immutable rule outlives matching, selection and action dispatch.
#[derive(Debug)]
pub(super) struct Hit<'a> {
    pub rule: &'a crate::model::compiled::Rule,
    pub bindings: Row<'a>,
}

/// Read-only view of a complete matching or policy selection batch.
/// Borrowed only for the duration of the observer callback.
#[derive(Clone, Copy)]
pub struct Hits<'a>(pub(super) &'a [Hit<'a>]);

impl<'a> Hits<'a> {
    /// Rows follow matching or selection order. Each row exposes its rule ID
    /// and the binding name to zero-based input index mapping. Binding
    /// iteration order is unspecified. No fact data is copied or exposed.
    pub fn rows(
        self,
    ) -> impl ExactSizeIterator<Item = (&'a str, impl Iterator<Item = (&'a str, usize)>)> {
        self.0.iter().map(|hit| {
            let bindings = hit
                .bindings
                .iter()
                .map(|(name, handle)| (name, handle.index()));
            (hit.rule.id.as_ref(), bindings)
        })
    }
}
