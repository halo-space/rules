use super::{
    Options, Runner,
    session::{Mode, Session},
};
use crate::explain::{Failure, Report, Trace};
use crate::{Context, Message};

impl Runner {
    /// Runs once with the same controls and observer as [`Self::run_with_options`].
    /// Records only calls that started, bounded by the plan's step limit.
    ///
    /// # Errors
    ///
    /// Returns the original run error and reached steps, without output.
    pub async fn explain(
        &self,
        context: Context,
        message: Message,
        options: Options,
    ) -> Result<Report, Failure> {
        let trace = Trace::default();
        let result = Session::new(&self.plan, &context, &options, Mode::Explain(&trace))
            .run(message)
            .await;
        let steps = trace.finish(&self.plan);
        match result {
            Ok(output) => Ok(Report { output, steps }),
            Err(error) => Err(Failure { error, steps }),
        }
    }
}
