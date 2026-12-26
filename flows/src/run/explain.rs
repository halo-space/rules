use super::{
    Input, Options,
    session::{self, Mode},
};
use crate::Runner;
use crate::explain::{Failure, Report, Trace};

impl Runner {
    /// Runs once with the same controls and observer as [`Self::run_with`].
    /// Records only calls that started, bounded by the plan's step limit.
    ///
    /// # Errors
    ///
    /// Returns the original run error and reached steps, without output.
    pub async fn explain(
        &self,
        input: impl Into<Input>,
        options: Options,
    ) -> Result<Report, Failure> {
        let trace = Trace::default();
        let result = session::run(&self.plan, input.into(), options, Mode::Explain(&trace)).await;
        let steps = trace.finish();
        match result {
            Ok(output) => Ok(Report { output, steps }),
            Err(error) => Err(Failure { error, steps }),
        }
    }
}
