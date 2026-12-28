use super::buffer::Work;
use super::session::{Mode, Session};
use crate::flow::Node;
use crate::{Error, Outcome};

pub(super) struct Reply {
    pub source: usize,
    pub step: usize,
    pub bytes: usize,
    pub result: Result<Outcome, Error>,
}

impl Session<'_> {
    pub(super) async fn invoke(&self, work: Work, step: usize) -> Reply {
        let source = work.node;
        let plan_node = &self.plan.nodes[source];
        let ctx = Node::new(self.vars, self.options, &plan_node.id, step);
        let result = match ctx.check() {
            Ok(()) => {
                if let Mode::Explain(trace) = self.mode {
                    trace.start(&plan_node.id, step);
                }
                // Keep callback arguments out of the suspended component future.
                if let Some((observer, call)) = self.observation(source, step) {
                    observer.on_start(call);
                }
                let call = plan_node.component.execute(&ctx, work.message);
                let result = self.options.wait(&ctx, call).await;
                if let Some((observer, call)) = self.observation(source, step) {
                    observer.on_finish(call, result.as_ref().map(|_| ()));
                }
                result
            }
            Err(error) => Err(error),
        };
        Reply {
            source,
            step,
            bytes: work.bytes,
            result,
        }
    }
}
