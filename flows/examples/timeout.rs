//! An end-to-end Flow deadline and a shorter host I/O timeout.
use std::future::pending;
use std::time::{Duration, Instant};

use flows::{Error, Message, Outcome, Registry, Runner, error::Code, run::Options};
use tokio::time::timeout;

fn reader(io: Duration) -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("read", [], move |_, _| {
        Box::pin(async move {
            // Replace the silent read with a cancellation-safe client call.
            let data = timeout(io, pending::<Message>())
                .await
                .map_err(|_| Error::new(Code::ComponentExecution, "read timed out"))?;
            Ok(Outcome::Complete(data))
        })
    })?;
    Runner::build(
        r#"{"id":"document","entry":"fetch","nodes":[{"id":"fetch","kind":"read"}]}"#,
        &registry,
    )
}

async fn request(io: Duration, total: Duration) -> Result<(), Error> {
    let runner = reader(io)?;
    let options = Options::new().with_deadline(Instant::now() + total);
    runner.run_with(Message::new("doc-1"), options).await?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    let short = Duration::from_millis(30);
    let long = Duration::from_secs(5);
    for (io, total, expected) in [
        (short, long, Code::ComponentExecution),
        (long, short, Code::DeadlineExceeded),
    ] {
        let error = runtime
            .block_on(request(io, total))
            .expect_err("the read never completes");
        assert_eq!(error.code(), expected);
        assert_eq!((error.node(), error.step()), (Some("fetch"), Some(1)));
        println!("{error}");
    }
    Ok(())
}
