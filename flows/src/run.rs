use std::collections::VecDeque;
use std::sync::Arc;

use crate::error::{Error, ErrorCode};
use crate::flow::Context as FlowContext;
use crate::limits::checked_add;
use crate::{Completion, Context, Message, Outcome, Output, Plan, Route};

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
        checked_add("pending branches", 0, 1, self.plan.limits.max_pending)?;
        let mut pending = VecDeque::from([Work {
            node: self.plan.entry,
            message,
        }]);
        let mut completions = Vec::new();
        let mut steps = 0_usize;

        while let Some(work) = pending.pop_front() {
            let next_step = steps.saturating_add(1);
            let node = &self.plan.nodes[work.node];
            options.check(&node.id, next_step)?;
            steps = checked_add("executed steps", steps, 1, self.plan.limits.max_steps)?;
            let execution_context = FlowContext::new(&context, &options, &node.id, steps);
            let outcome = node
                .component
                .execute(&execution_context, work.message)
                .await
                .map_err(|error| error.with_context(&node.id, Some(steps)))?;
            options.check(&node.id, steps)?;

            match outcome {
                Outcome::Complete(message) => {
                    push_completion(
                        &mut completions,
                        Completion::Explicit {
                            node: node.id.clone(),
                            message,
                        },
                        self.plan.limits.max_completions,
                    )?;
                }
                Outcome::Emit(emissions) => {
                    if emissions.is_empty() {
                        return Err(Error::new(
                            ErrorCode::ComponentExecution,
                            "component emitted no routes",
                        )
                        .with_context(&node.id, Some(steps)));
                    }
                    for emission in emissions {
                        let (route, message) = emission.into_parts();
                        if !node.routes.contains(&route) {
                            return Err(Error::new(
                                ErrorCode::UnsupportedRoute,
                                format!("component emitted undeclared route '{route}'"),
                            )
                            .with_context(&node.id, Some(steps)));
                        }
                        dispatch(
                            &self.plan,
                            work.node,
                            &node.id,
                            route,
                            message,
                            &mut pending,
                            &mut completions,
                        )
                        .map_err(|error| error.with_context(&node.id, Some(steps)))?;
                    }
                }
            }
        }

        Ok(Output::new(self.plan.id.clone(), steps, completions))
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
    for target in targets {
        pending.push_back(Work {
            node: target,
            message: message.clone(),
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
