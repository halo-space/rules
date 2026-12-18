//! Compare two admission policies over identical asynchronous branch work.
//! Graph construction, serialization and host I/O are outside the timer.

use std::cell::Cell;
use std::time::{Duration, Instant};

use futures_util::stream::{self, FuturesUnordered, StreamExt};

const WIDTH: usize = 3;
const DELAYS: [u64; 9] = [1, 1, 15, 1, 15, 1, 15, 1, 1];
const BYTES: usize = 1024;

#[derive(Default)]
struct Probe {
    started: Cell<usize>,
    active: Cell<usize>,
    peak: Cell<usize>,
    waiting: Cell<usize>,
    staged: Cell<usize>,
}

struct Reply {
    step: usize,
    bytes: Vec<u8>,
}

impl Probe {
    async fn call(&self, step: usize, fail: Option<usize>) -> Result<Reply, usize> {
        self.started.set(self.started.get() + 1);
        self.active.set(self.active.get() + 1);
        self.peak.set(self.peak.get().max(self.active.get()));
        tokio::time::sleep(Duration::from_millis(DELAYS[step - 1])).await;
        self.active.set(self.active.get() - 1);
        if fail == Some(step) {
            return Err(step);
        }
        self.waiting.set(self.waiting.get() + BYTES);
        self.staged.set(self.staged.get().max(self.waiting.get()));
        Ok(Reply {
            step,
            bytes: vec![0; BYTES],
        })
    }

    fn commit(&self, reply: Reply, next: usize) {
        assert_eq!(reply.step, next);
        self.waiting.set(self.waiting.get() - reply.bytes.len());
        std::hint::black_box(reply);
    }
}

#[derive(Clone, Copy, Debug)]
enum Policy {
    Group,
    Window,
}

impl Policy {
    async fn run(self, probe: &Probe, fail: Option<usize>) -> Result<(), usize> {
        let calls = (1..=DELAYS.len()).map(|step| probe.call(step, fail));
        let mut next = 1;
        match self {
            Self::Group => {
                let mut calls = calls.peekable();
                while calls.peek().is_some() {
                    let pending: FuturesUnordered<_> = calls.by_ref().take(WIDTH).collect();
                    let mut replies = pending.collect::<Vec<_>>().await;
                    replies.sort_unstable_by_key(|r| match r {
                        Ok(reply) => reply.step,
                        Err(step) => *step,
                    });
                    for reply in replies {
                        probe.commit(reply?, next);
                        next += 1;
                    }
                }
            }
            Self::Window => {
                // Completed but uncommitted results also occupy a window slot.
                let mut pending = stream::iter(calls).buffered(WIDTH);
                while let Some(reply) = pending.next().await {
                    probe.commit(reply?, next);
                    next += 1;
                }
            }
        }
        assert_eq!(next, DELAYS.len() + 1);
        assert_eq!(probe.waiting.get(), 0);
        Ok(())
    }
}

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("timer");
    let runs = if cfg!(debug_assertions) { 1 } else { 9 };
    for policy in [Policy::Group, Policy::Window] {
        let mut times = Vec::new();
        let mut active = 0;
        let mut staged = 0;
        for _ in 0..runs {
            let probe = Probe::default();
            let start = Instant::now();
            runtime
                .block_on(policy.run(&probe, None))
                .expect("complete");
            times.push(start.elapsed().as_micros());
            active = active.max(probe.peak.get());
            staged = staged.max(probe.staged.get());
        }
        assert!(active <= WIDTH && staged <= WIDTH * BYTES);
        times.sort_unstable();
        let failure = Probe::default();
        assert_eq!(runtime.block_on(policy.run(&failure, Some(3))), Err(3));
        println!(
            "{policy:?} median={}us active={active} staged={staged}B starts_on_failure={}",
            times[runs / 2],
            failure.started.get()
        );
    }
}
