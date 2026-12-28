//! One local load exercise per process. See ci/load.py for the host envelope.
mod dependency;
mod metrics;
mod orders;
mod profile;
mod switch;
#[cfg(test)]
mod tests;

use std::io::{self, Read};
use std::pin::Pin;
use std::task::{Context, Waker};

use profile::Profile;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn check(condition: bool, message: &'static str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn main() -> Result<()> {
    check(
        !cfg!(debug_assertions),
        "build the load exercise with --release",
    )?;
    let name = std::env::args().nth(1).ok_or("expected a load scenario")?;
    let mut input = String::new();
    io::stdin()
        .take(profile::MAX_BYTES as u64 + 1)
        .read_to_string(&mut input)?;
    let profile = Profile::parse(&input)?;
    let run = match name.as_str() {
        "wide" => orders::wide(&profile),
        "cold" => orders::cold(&profile),
        "burst" => pollster::block_on(dependency::burst(&profile)),
        "slow" => pollster::block_on(dependency::slow(&profile)),
        "switch" => pollster::block_on(switch::run(&profile)),
        _ => return Err("unknown load scenario".into()),
    }?;
    println!("{}", serde_json::to_string(&run)?);
    Ok(())
}

// Begin a controlled call and leave it in flight across a host state change.
fn suspend<F: Future>(future: Pin<&mut F>) -> Result<()> {
    check(
        future
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending(),
        "expected an in-flight request",
    )
}

fn completion(output: &flows::Output) -> Result<&serde_json::Value> {
    let [item] = output.completions() else {
        return Err("expected one completion".into());
    };
    Ok(item.message().payload())
}
