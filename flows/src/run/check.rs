use super::{Input, View};
use crate::{Error, Message, Runner, Vars};

/// An item accepted by [`Runner::check_batch`].
///
/// Borrow `&Message`, `&Input`, `&(Vars, Message)` or `(&Vars, &Message)`
/// to retain the original JSON. Use [`View`] to mix borrowed forms.
/// The stream converts owned items to [`Input`] only when requested.
///
/// This bound is sealed. Custom owned inputs need only implement `Into<Input>`.
/// Execution still requires ownership.
///
/// ```compile_fail
/// fn execute(runner: &flows::Runner, messages: &[flows::Message]) {
///     let _ = runner.batch(messages, flows::run::Options::new());
/// }
/// ```
pub trait Check: Sealed {}

impl<T: Sealed> Check for T {}

pub trait Sealed {
    fn preflight(self, runner: &Runner) -> Result<(), Error>;
}

impl<T: Into<Input>> Sealed for T {
    fn preflight(self, runner: &Runner) -> Result<(), Error> {
        let input: Input = self.into();
        runner.check(&input)
    }
}

impl Sealed for &Message {
    fn preflight(self, runner: &Runner) -> Result<(), Error> {
        runner.check(self)
    }
}

impl Sealed for &Input {
    fn preflight(self, runner: &Runner) -> Result<(), Error> {
        runner.check(self)
    }
}

impl Sealed for &(Vars, Message) {
    fn preflight(self, runner: &Runner) -> Result<(), Error> {
        runner.check(self)
    }
}

impl Sealed for (&Vars, &Message) {
    fn preflight(self, runner: &Runner) -> Result<(), Error> {
        runner.check(self)
    }
}

impl Sealed for View<'_> {
    fn preflight(self, runner: &Runner) -> Result<(), Error> {
        runner.check(self)
    }
}
