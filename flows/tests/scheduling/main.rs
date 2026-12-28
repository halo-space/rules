use std::future::poll_fn;
use std::sync::Arc;
use std::task::Poll;

use flows::{Emit, Error, Limits, Message, Outcome, Registry, Route, Runner, run::Options};
use serde_json::json;

mod batch;
mod branches;
mod bytes;
mod deadline;
mod observation;
mod output;
mod preflight;
mod stage;

fn options(width: usize) -> Options {
    Options::new().with_concurrency(width.try_into().expect("positive width"))
}

// Suspend once so another ready sibling can make progress without a timer.
async fn pause() {
    let mut ready = false;
    poll_fn(move |cx| {
        if ready {
            return Poll::Ready(());
        }
        ready = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await;
}

fn send(message: Message) -> Result<Outcome, Error> {
    Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)]))
}

fn fan(mut registry: Registry, limits: Limits) -> Result<Runner, Error> {
    registry.bind("split", ["next"], |_, message| {
        Box::pin(async move { send(message) })
    })?;
    let graph = json!({
        "id":"fan","entry":"start",
        "nodes":[
            {"id":"start","kind":"split"},
            {"id":"a","kind":"work"},{"id":"b","kind":"work"},{"id":"c","kind":"work"},
            {"id":"end","kind":"end"}
        ],
        "edges":[
            {"from":"start","to":"a","route":"next"},
            {"from":"start","to":"b","route":"next"},
            {"from":"start","to":"c","route":"next"},
            {"from":"a","to":"end","route":"next"},
            {"from":"b","to":"end","route":"next"},
            {"from":"c","to":"end","route":"next"}
        ]
    });
    Runner::build_with(graph.to_string(), &registry, limits)
}

#[derive(Default)]
struct Probe {
    active: std::sync::atomic::AtomicUsize,
    peak: std::sync::atomic::AtomicUsize,
    done: std::sync::Mutex<Vec<usize>>,
}

impl Probe {
    async fn visit(&self, id: usize) {
        use std::sync::atomic::Ordering::SeqCst;
        let live = self.active.fetch_add(1, SeqCst) + 1;
        self.peak.fetch_max(live, SeqCst);
        if id.is_multiple_of(2) {
            pause().await;
        }
        self.active.fetch_sub(1, SeqCst);
        self.done.lock().expect("visits").push(id);
    }

    fn peak(&self) -> usize {
        self.peak.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn done(&self) -> Vec<usize> {
        self.done.lock().expect("visits").clone()
    }

    fn registry(self: &Arc<Self>) -> Result<Registry, Error> {
        let mut registry = Registry::new();
        let probe = self.clone();
        registry.bind("work", ["next"], move |ctx, message| {
            let probe = probe.clone();
            Box::pin(async move {
                probe.visit(ctx.step()).await;
                send(Message::new(json!([
                    ctx.id(),
                    ctx.step(),
                    message.payload()
                ])))
            })
        })?;
        registry.bind("end", [], |_, message| {
            Box::pin(async move { Ok(Outcome::Complete(message)) })
        })?;
        Ok(registry)
    }
}
