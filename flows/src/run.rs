use std::collections::VecDeque;
use std::sync::Arc;

use crate::error::{Error, ErrorCode};
use crate::flow::Context as FlowContext;
use crate::limits::checked_add;
use crate::{Completion, Context, Message, Outcome, Output, Plan, Route, Stats};

mod cancellation;
mod options;

pub use cancellation::Cancellation;
pub use options::Options;

#[derive(Debug, Clone)]
pub struct Runner {
    plan: Arc<Plan>,
}

struct Work {
    node: usize,
    message: Message,
}

impl Runner {
    #[must_use]
    pub fn new(plan: Plan) -> Self {
        Self {
            plan: Arc::new(plan),
        }
    }

    /// Runs one message with an empty execution context.
    ///
    /// # Errors
    ///
    /// Returns an error when a component fails, violates its route contract, or
    /// execution exceeds configured limits.
    pub async fn run(&self, message: Message) -> Result<Output, Error> {
        self.run_with_options(Context::new(), message, Options::new())
            .await
    }

    /// Runs one message with caller-provided immutable context variables.
    ///
    /// # Errors
    ///
    /// Returns an error when a component fails, violates its route contract, or
    /// execution exceeds configured limits.
    pub async fn run_with(&self, context: Context, message: Message) -> Result<Output, Error> {
        self.run_with_options(context, message, Options::new())
            .await
    }

    /// Runs one message with explicit deadline and cancellation controls.
    ///
    /// # Errors
    ///
    /// Returns an error when a component fails, a route is invalid, a limit is
    /// exceeded, the deadline elapses, or the cancellation token is cancelled.
    pub async fn run_with_options(
        &self,
        context: Context,
        message: Message,
        options: Options,
    ) -> Result<Output, Error> {
        let entry = &self.plan.nodes[self.plan.entry];
        checked_add("pending branches", 0, 1, self.plan.limits.max_pending)
            .map_err(|error| error.with_context(&entry.id, Some(1)))?;
        message
            .check_size(self.plan.limits.max_message_bytes)
            .map_err(|error| error.with_context(&entry.id, Some(1)))?;
        let mut pending = VecDeque::from([Work {
            node: self.plan.entry,
            message,
        }]);
        let mut completions = Vec::new();
        let mut stats = Stats::default();

        while let Some(work) = pending.pop_front() {
            let next_step = stats.steps.saturating_add(1);
            let node = &self.plan.nodes[work.node];
            options.check(&node.id, next_step)?;
            stats.steps = checked_add("executed steps", stats.steps, 1, self.plan.limits.max_steps)
                .map_err(|error| error.with_context(&node.id, Some(next_step)))?;
            let flow_context = FlowContext::new(&context, &options, &node.id, stats.steps);
            let outcome = node
                .component
                .execute(&flow_context, work.message)
                .await
                .map_err(|error| error.with_context(&node.id, Some(stats.steps)))?;
            options.check(&node.id, stats.steps)?;

            match outcome {
                Outcome::Complete(message) => {
                    message
                        .check_size(self.plan.limits.max_message_bytes)
                        .map_err(|error| error.with_context(&node.id, Some(stats.steps)))?;
                    push_completion(
                        &mut completions,
                        Completion::Complete {
                            node: node.id.clone(),
                            message,
                        },
                        self.plan.limits.max_completions,
                    )
                    .map_err(|error| error.with_context(&node.id, Some(stats.steps)))?;
                    stats.completions = completions.len();
                }
                Outcome::Emit(emissions) => {
                    if emissions.is_empty() {
                        return Err(Error::new(
                            ErrorCode::ComponentExecution,
                            "component emitted no routes",
                        )
                        .with_context(&node.id, Some(stats.steps)));
                    }
                    let count = emissions.len();
                    for emission in emissions {
                        let (route, message) = emission.into_parts();
                        if !node.routes.contains(&route) {
                            return Err(Error::new(
                                ErrorCode::UnsupportedRoute,
                                format!("component emitted undeclared route '{route}'"),
                            )
                            .with_context(&node.id, Some(stats.steps)));
                        }
                        message
                            .check_size(self.plan.limits.max_message_bytes)
                            .map_err(|error| error.with_context(&node.id, Some(stats.steps)))?;
                        dispatch(
                            &self.plan,
                            work.node,
                            &node.id,
                            route,
                            message,
                            &mut pending,
                            &mut completions,
                        )
                        .map_err(|error| error.with_context(&node.id, Some(stats.steps)))?;
                    }
                    stats.completions = completions.len();
                    stats.emits = checked_add("emissions", stats.emits, count, usize::MAX)
                        .map_err(|error| error.with_context(&node.id, Some(stats.steps)))?;
                }
            }
        }

        Ok(Output::new(self.plan.id.clone(), stats, completions))
    }
}

fn dispatch(
    plan: &Plan,
    source: usize,
    node: &str,
    route: Route,
    message: Message,
    pending: &mut VecDeque<Work>,
    completions: &mut Vec<Completion>,
) -> Result<(), Error> {
    let targets = plan.edges[source]
        .iter()
        .filter(|edge| edge.route == route)
        .map(|edge| edge.target)
        .collect::<Vec<_>>();
    if targets.is_empty() {
        return push_completion(
            completions,
            Completion::Unhandled {
                node: node.to_owned(),
                route,
                message,
            },
            plan.limits.max_completions,
        );
    }

    checked_add(
        "pending branches",
        pending.len(),
        targets.len(),
        plan.limits.max_pending,
    )?;
    let target_count = targets.len();
    let mut message = Some(message);
    let ownership_error = || {
        Error::new(
            ErrorCode::ComponentExecution,
            "fan-out message ownership was lost",
        )
    };
    for (index, target) in targets.into_iter().enumerate() {
        let message = if index + 1 == target_count {
            message.take().ok_or_else(ownership_error)?
        } else {
            message.clone().ok_or_else(ownership_error)?
        };
        pending.push_back(Work {
            node: target,
            message,
        });
    }
    Ok(())
}

fn push_completion(
    completions: &mut Vec<Completion>,
    completion: Completion,
    max: usize,
) -> Result<(), Error> {
    checked_add("completed branches", completions.len(), 1, max)?;
    completions.push(completion);
    Ok(())
}
