use super::{
    Input, Options,
    session::{Mode, Session},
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
        let Input { vars, message } = input.into();
        let trace = Trace::default();
        let result = Session::new(&self.plan, &vars, &options, Mode::Explain(&trace))
            .run(message)
            .await;
        let steps = trace.finish();
        match result {
            Ok(output) => Ok(Report { output, steps }),
            Err(error) => Err(Failure { error, steps }),
        }
    }
}
