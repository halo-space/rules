use super::buffer::Work;
use super::session::{Mode, Session};
use crate::flow::Context;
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
        let node = &self.plan.nodes[source];
        let context = Context::new(self.context, self.options, &node.id, step);
        let result = match context.check() {
            Ok(()) => {
                let call = self.call(source, step);
                if let Mode::Explain(trace) = self.mode {
                    trace.start(source, step);
                }
                if let Some(observer) = &self.options.observer {
                    observer.on_start(call);
                }
                let result = node.component.execute(&context, work.message).await;
                if let Some(observer) = &self.options.observer {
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
