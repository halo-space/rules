use std::collections::BTreeMap;

use flows::{
    Emit, Error, Limits, Message, Outcome, Registry, Route, Runner, Stats, Vars, error::Code,
    run::Options,
};
use pollster::block_on;
use serde_json::{Value, json};

use super::rounds;

fn send(message: Message) -> Result<Outcome, Error> {
    Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)]))
}

fn build() -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("split", ["next"], |_, message| {
        Box::pin(async move { send(message) })
    })?;
    registry.bind("part", ["next"], |ctx, message| {
        Box::pin(async move {
            let (payload, metadata) = message.into_parts();
            if ctx.id() == "b" && payload.is_null() {
                return Err(Error::new(Code::ComponentExecution, "rejected part"));
            }
            let part = json!([ctx.id(), payload, ctx.vars().get("tag")]);
            send(Message::with_metadata(part, metadata))
        })
    })?;
    registry.bind("end", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;

    // The direct edge leaves a partial join even if the two workers run together.
    let graph = json!({
        "id":"parts","entry":"start","strict":true,
        "nodes":[
            {"id":"start","kind":"split"},
            {"id":"a","kind":"part"},{"id":"b","kind":"part"},
            {"id":"end","kind":"end","join":["b","start","a"]}
        ],
        "edges":[
            {"from":"start","to":"end","route":"next"},
            {"from":"start","to":"a","route":"next"},
            {"from":"start","to":"b","route":"next"},
            {"from":"a","to":"end","route":"next"},
            {"from":"b","to":"end","route":"next"}
        ]
    });
    let mut limits = Limits::default();
    limits.run.max_steps = 4;
    limits.run.max_pending = 3;
    limits.run.max_completions = 1;
    Runner::build_with(graph, &registry, limits)
}

#[test]
fn partial_joins_do_not_survive_a_run() -> Result<(), Error> {
    let runner = build()?;
    let parallel = Options::new().with_concurrency(2.try_into().expect("positive width"));
    for id in 0..rounds() {
        let options = if id.is_multiple_of(2) {
            Options::new()
        } else {
            parallel.clone()
        };
        let error = block_on(runner.run_with(Message::new(Value::Null), options.clone()))
            .expect_err("second worker rejects null");
        assert_eq!(error.code(), Code::ComponentExecution);
        assert_eq!((error.node(), error.step()), (Some("b"), Some(3)));

        let tag = format!("item-{id}");
        let vars = Vars::from(BTreeMap::from([("tag".into(), json!(tag))]));
        let message = Message::with_metadata(id, [("seq".into(), json!(id))].into());
        let output = block_on(runner.run_with((vars, message), options))?;
        assert_eq!(
            *output.stats(),
            Stats {
                steps: 4,
                emits: 3,
                completions: 1
            }
        );
        let [end] = output.completions() else {
            panic!("one joined output")
        };
        assert_eq!(end.node(), "end");
        assert_eq!(end.message().metadata()["seq"], id);
        assert_eq!(
            end.message().payload(),
            &json!([["b", id, tag], id, ["a", id, tag]])
        );
    }
    Ok(())
}
