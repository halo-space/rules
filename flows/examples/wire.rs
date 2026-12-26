//! Check the final host envelope before handing its bytes to a transport.
use std::error::Error;

use flows::{Message, Outcome, Output, Registry, Runner};
use rules::json::encode;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const MAX_BYTES: usize = 64 * 1024;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Reply {
    request: String,
    output: Output,
}

fn reply(runner: &Runner, depth: usize) -> Result<Reply, flows::Error> {
    let payload = (0..depth).fold(Value::Null, |child, _| Value::Array(vec![child]));
    let output = pollster::block_on(runner.run(Message::new(payload)))?;
    Ok(Reply {
        request: "doc-42".into(),
        output,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut registry = Registry::new();
    registry.bind("finish", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let runner = Runner::build(
        r#"{"id":"document","entry":"s","nodes":[{"id":"s","kind":"finish"}]}"#,
        &registry,
    )?;

    // Reply, Output, completions, Completion and Message take five levels.
    let record = reply(&runner, 122)?;
    let bytes = encode(&record, MAX_BYTES)?;
    // A host can now send these exact bytes. The receiver limits its input too.
    assert!(bytes.len() <= MAX_BYTES);
    assert_eq!(serde_json::from_slice::<Reply>(&bytes)?, record);
    println!("Accepted {} bytes for {}", bytes.len(), record.request);

    // Local execution still succeeds. Adding Reply would exceed the wire limit.
    let deep = reply(&runner, 123)?;
    let error = encode(&deep, MAX_BYTES).expect_err("one extra wrapper");
    assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
    assert_eq!(deep.output.completions().len(), 1);
    println!("Kept {} local: {error}", deep.request);
    Ok(())
}
