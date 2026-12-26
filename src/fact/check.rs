use super::Input;
use crate::limits::Run;
use crate::{Error, Fact, runtime};

/// Inputs accepted by [`Engine::check`](crate::Engine::check) and
/// [`Engine::check_batch`](crate::Engine::check_batch).
///
/// Accepts every [`Input`], plus `&Fact`, `&[Fact]`, `&Vec<Fact>` and
/// `&[Fact; N]`. Borrowed data stays with its owner even on rejection.
/// This bound is sealed. Implement [`Input`] for custom conversions.
///
/// Execution still takes ownership of built-in facts.
///
/// ```compile_fail
/// fn run(engine: &rules::Engine, fact: &rules::Fact) {
///     let _ = engine.execute(fact);
/// }
/// ```
pub trait Check: Sealed {}

impl<T: Sealed> Check for T {}

/// Select ownership before validation. Only owned inputs need conversion and cleanup.
pub trait Sealed {
    fn preflight(self, limits: &Run) -> Result<(), Error>;
}

impl<T: Input> Sealed for T {
    fn preflight(self, limits: &Run) -> Result<(), Error> {
        runtime::admit(self, limits).map(drop)
    }
}

impl Sealed for &Fact {
    fn preflight(self, limits: &Run) -> Result<(), Error> {
        runtime::check(std::slice::from_ref(self), limits)
    }
}

impl Sealed for &[Fact] {
    fn preflight(self, limits: &Run) -> Result<(), Error> {
        runtime::check(self, limits)
    }
}

impl Sealed for &Vec<Fact> {
    fn preflight(self, limits: &Run) -> Result<(), Error> {
        runtime::check(self, limits)
    }
}

impl<const N: usize> Sealed for &[Fact; N] {
    fn preflight(self, limits: &Run) -> Result<(), Error> {
        runtime::check(self, limits)
    }
}
