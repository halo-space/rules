//! A host supplies two independent document readers and one sink.
use flows::{Context, Emit, Error, Message, Outcome, Plan, Registry, Route, Runner, run::Options};
use futures_util::TryStreamExt;
use serde_json::json;

const GRAPH: &str = r#"{
    "id":"document","entry":"split","strict":true,
    "nodes":[
        {"id":"split","kind":"split"},
        {"id":"tags","kind":"tags"},
        {"id":"text","kind":"text"},
        {"id":"index","kind":"index","join":["text","tags"]}
    ],
    "edges":[
        {"from":"split","to":"tags","route":"next"},
        {"from":"split","to":"text","route":"next"},
        {"from":"tags","to":"index","route":"next"},
        {"from":"text","to":"index","route":"next"}
    ]
}"#;

fn next(message: Message) -> Result<Outcome, Error> {
    Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)]))
}

fn reader() -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("split", ["next"], |_, message| {
        Box::pin(async move { next(message) })
    })?;
    registry.bind("tags", ["next"], |_, message| {
        Box::pin(async move {
            let (_, metadata) = message.into_parts();
            next(Message::with_metadata(json!(["invoice"]), metadata))
        })
    })?;
    registry.bind("text", ["next"], |ctx, message| {
        Box::pin(async move {
            ctx.check()?;
            let (id, metadata) = message.into_parts();
            next(Message::with_metadata(
                json!({"id":id,"text":"Total 42"}),
                metadata,
            ))
        })
    })?;
    registry.bind("index", [], |_, message| {
        Box::pin(async move {
            let (parts, metadata) = message.into_parts();
            let record = json!({"document":parts[0], "tags":parts[1]});
            Ok(Outcome::Complete(Message::with_metadata(record, metadata)))
        })
    })?;
    Plan::from_json(GRAPH, &registry).map(Runner::new)
}

fn document(id: u32) -> Message {
    Message::with_metadata(
        id,
        [
            ("tenant".into(), json!("shop")),
            ("request".into(), json!(format!("req-{id}"))),
        ]
        .into(),
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runner = reader()?;
    let options = Options::new().with_concurrency(2.try_into()?);

    // One document, two concurrent readers.
    let single =
        pollster::block_on(runner.run_with_options(Context::new(), document(1), options.clone()))?;
    assert_eq!(single.completions().len(), 1);
    assert_eq!(
        single.completions()[0].message().payload(),
        &json!({
            "document":{"id":1, "text":"Total 42"}, "tags":["invoice"]
        })
    );

    // Two documents at a time. Each document runs its readers serially.
    let stream = runner.batch((1..=3).map(document), options)?;
    let outputs = pollster::block_on(stream.try_collect::<Vec<_>>())?;
    assert_eq!(outputs[0], single);
    for (id, output) in (1..=3).zip(outputs) {
        let message = output.completions()[0].message();
        assert_eq!(message.metadata(), document(id).metadata());
        assert_eq!(message.payload()["document"]["id"], id);
        println!("{}", serde_json::to_string(message)?);
    }
    Ok(())
}
