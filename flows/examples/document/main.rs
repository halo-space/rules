use flows::{Completion, Message, Runner};
use serde_json::json;

mod plan;
mod stage;
#[cfg(test)]
mod tests;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let steps = args.next().map(|s| s.parse()).transpose()?.unwrap_or(4);
    let id = args.next().unwrap_or_else(|| "guide".to_owned());
    let request = args.next().unwrap_or_else(|| "req-1".to_owned());
    let tenant = args.next().unwrap_or_else(|| "demo".to_owned());

    let input = Message::with_metadata(
        json!({"object": format!("s3://docs/{id}.pdf"), "stages": []}),
        [
            ("document".to_owned(), json!(id)),
            ("request".to_owned(), json!(request)),
            ("tenant".to_owned(), json!(tenant)),
        ]
        .into(),
    );
    let runner = Runner::new(plan::build(steps)?);
    let output = pollster::block_on(runner.run(input))?;
    let [Completion::Complete { message, .. }] = output.completions() else {
        return Err("expected one completed document".into());
    };
    assert_eq!(output.stats().steps, steps);
    assert_eq!(output.stats().emits, steps - 1);
    assert_eq!(message.metadata()["document"], id);
    assert_eq!(message.metadata()["request"], request);
    assert_eq!(message.metadata()["tenant"], tenant);
    println!("{}", serde_json::to_string_pretty(message)?);
    Ok(())
}
