use flows::error::Join;
use flows::{
    Emit, Error, Limits, Message, Outcome, Registry, Route, Runner, Vars, error::Code, run::Options,
};
use serde_json::{Value, json};

fn graph() -> Value {
    json!({
        "id":"join","entry":"split","strict":true,
        "nodes":[
            {"id":"split","kind":"send"},
            {"id":"left","kind":"send"},
            {"id":"right","kind":"send"},
            {"id":"end","kind":"end","join":["right","left"]}
        ],
        "edges":[
            {"from":"split","to":"left","route":"next"},
            {"from":"split","to":"right","route":"next"},
            {"from":"left","to":"end","route":"next"},
            {"from":"right","to":"end","route":"next"}
        ]
    })
}

fn build(graph: &Value, limits: Limits) -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("send", ["next"], |ctx, message| {
        Box::pin(async move {
            let id = ctx.id();
            let (payload, mut metadata) = message.into_parts();
            if (id == "split" && payload == "skip") || (id == "right" && payload == "partial") {
                return Ok(Outcome::Complete(Message::with_metadata(payload, metadata)));
            }
            if id == "right" && payload == "conflict" {
                metadata.insert("tenant".into(), json!("other"));
            }
            let repeat =
                (id == "left" && payload == "early") || (id == "right" && payload == "late");
            let value = if id == "split" {
                payload
            } else {
                json!([id, payload])
            };
            let emit = Emit::new(Route::new("next")?, Message::with_metadata(value, metadata));
            Ok(Outcome::Emit(if repeat {
                vec![emit.clone(), emit]
            } else {
                vec![emit]
            }))
        })
    })?;
    registry.bind("end", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    Runner::build_with(graph.to_string(), &registry, limits)
}

#[test]
fn requires_all_direct_sources_once_before_building_components() {
    let mut input = graph();
    for names in [
        json!([]),
        json!(["left"]),
        json!(["left", "left"]),
        json!(["left", "unknown"]),
        json!(["left", "split"]),
        json!(["left", "right", "split"]),
    ] {
        input["nodes"][3]["join"] = names;
        let error = Runner::build(input.to_string(), &Registry::new()).expect_err("invalid join");
        assert_eq!(error.code(), Code::InvalidDefinition);
        assert_eq!(error.node(), Some("end"));
    }
    input["nodes"][3]["join"] = Value::Null;
    let error = Runner::build(input.to_string(), &Registry::new()).expect_err("null join");
    assert_eq!(error.code(), Code::InvalidJson);
}

#[test]
fn joins_once_in_declared_order_per_run() -> Result<(), Error> {
    let runner = build(&graph(), Limits::default())?;
    for value in [json!(null), json!("doc")] {
        let input = Message::with_metadata(value.clone(), [("tenant".into(), json!("a"))].into());
        let serial = pollster::block_on(runner.run(input.clone()))?;
        let parallel = pollster::block_on(runner.run_with(
            input.clone(),
            Options::new().with_concurrency(2.try_into().expect("positive")),
        ))?;
        assert_eq!(serial, parallel);
        assert_eq!(serial.stats().steps, 4);
        assert_eq!(serial.stats().emits, 3);
        assert_eq!(serial.completions().len(), 1);
        let message = serial.completions()[0].message();
        assert_eq!(
            message.payload(),
            &json!([["right", value], ["left", value]])
        );
        assert_eq!(message.metadata(), input.metadata());
    }
    Ok(())
}

#[test]
fn ordinary_nodes_receive_each_message() -> Result<(), Error> {
    let mut input = graph();
    input["nodes"][3]
        .as_object_mut()
        .expect("node")
        .remove("join");
    let output = pollster::block_on(build(&input, Limits::default())?.run(Message::new(1)))?;
    assert_eq!(output.stats().steps, 5);
    assert_eq!(output.completions().len(), 2);
    assert_eq!(
        output.completions()[0].message().payload(),
        &json!(["left", 1])
    );
    assert_eq!(
        output.completions()[1].message().payload(),
        &json!(["right", 1])
    );
    Ok(())
}

#[test]
fn rejects_partial_duplicate_and_conflicting_inputs_but_allows_skipped_paths() -> Result<(), Error>
{
    let runner = build(&graph(), Limits::default())?;
    for (input, reason) in [
        ("partial", "right"),
        ("early", "more than one"),
        ("late", "more than one"),
        ("conflict", "metadata"),
    ] {
        let error = pollster::block_on(runner.run(Message::new(input))).expect_err("invalid join");
        assert_eq!(error.code(), Code::Join);
        assert_eq!(error.node(), Some("end"));
        assert!(error.message().contains(reason));
        assert_eq!(error.step(), None);
        let expected = match input {
            "partial" => Join::Missing(vec!["right".into()]),
            "early" => Join::Input {
                node: "left".into(),
                step: 2,
            },
            _ => Join::Input {
                node: "right".into(),
                step: 3,
            },
        };
        assert_eq!(error.join(), Some(&expected));
        let wire = serde_json::to_value(error.info()).expect("join info should serialize");
        let decoded: flows::error::Info =
            serde_json::from_value(wire).expect("join info should decode");
        assert_eq!(decoded, error.info());
        let concurrent = pollster::block_on(runner.run_with(
            Message::new(input),
            Options::new().with_concurrency(2.try_into().expect("positive")),
        ))
        .expect_err("invalid parallel join");
        assert_eq!(error, concurrent);
    }
    let output = pollster::block_on(runner.run(Message::new("skip")))?;
    assert_eq!(output.stats().steps, 1);
    assert_eq!(output.completions()[0].node(), "split");
    Ok(())
}

fn bytes(payload: Value) -> usize {
    serde_json::to_vec(&Message::new(payload))
        .expect("valid message")
        .len()
}

#[test]
fn charges_both_waiting_parts_and_checks_the_assembled_message() -> Result<(), Error> {
    let held = bytes(json!(["left", 1])) + bytes(json!(["right", 1]));
    let size = bytes(json!([["right", 1], ["left", 1]]));
    let mut limits = Limits::default();
    limits.run.max_message_bytes = size;
    limits.run.max_buffer_bytes = held;
    limits.run.max_pending = 2;
    pollster::block_on(build(&graph(), limits)?.run(Message::new(1)))?;
    let mut message = limits;
    message.run.max_message_bytes = size - 1;
    let mut buffer = limits;
    buffer.run.max_buffer_bytes = held - 1;
    for (limits, node, reason) in [
        (message, "end", "message bytes"),
        (buffer, "right", "buffer bytes"),
    ] {
        let error = pollster::block_on(build(&graph(), limits)?.run(Message::new(1)))
            .expect_err("join too large");
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.node(), Some(node));
        assert!(error.message().contains(reason));
        if node == "end" {
            assert_eq!(error.step(), None);
            assert_eq!(
                error.join(),
                Some(&Join::Input {
                    node: "right".into(),
                    step: 3
                })
            );
        } else {
            assert_eq!(error.step(), Some(3));
            assert_eq!(error.join(), None);
        }
    }
    Ok(())
}

#[test]
fn waiting_input_still_occupies_a_pending_slot() -> Result<(), Error> {
    let mut input = graph();
    input["nodes"]
        .as_array_mut()
        .expect("nodes")
        .push(json!({"id":"copy","kind":"end"}));
    input["edges"]
        .as_array_mut()
        .expect("edges")
        .push(json!({"from":"right","to":"copy","route":"next"}));
    let mut limits = Limits::default();
    limits.run.max_pending = 2;
    let error = pollster::block_on(build(&input, limits)?.run(Message::new(1)))
        .expect_err("fan-out blocked");
    assert_eq!(error.node(), Some("right"));
    assert!(error.message().contains("pending branches"));
    Ok(())
}

#[test]
fn cannot_omit_a_third_incoming_source() {
    let mut input = graph();
    input["edges"]
        .as_array_mut()
        .expect("edges")
        .push(json!({"from":"split","to":"end","route":"next"}));
    let error = Runner::build(input.to_string(), &Registry::new()).expect_err("missing source");
    assert_eq!(error.node(), Some("end"));
    assert!(error.message().contains("omits"));
}

#[test]
fn missing_sources_follow_the_declared_order_without_a_target_step() -> Result<(), Error> {
    let mut input = graph();
    input["nodes"][3]["join"] = json!(["third", "left", "right"]);
    input["nodes"]
        .as_array_mut()
        .expect("nodes")
        .push(json!({"id":"third","kind":"send"}));
    input["edges"].as_array_mut().expect("edges").extend([
        json!({"from":"split","to":"third","route":"next"}),
        json!({"from":"third","to":"end","route":"next"}),
    ]);
    let mut registry = Registry::new();
    registry.bind("send", ["next"], |ctx, message| {
        Box::pin(async move {
            if matches!(ctx.id(), "right" | "third") {
                Ok(Outcome::Complete(message))
            } else {
                Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)]))
            }
        })
    })?;
    registry.bind("end", [], |_, _| panic!("incomplete join"))?;
    let runner = Runner::build(input, &registry)?;
    let failure = pollster::block_on(runner.explain(Message::new(1), Options::new()))
        .expect_err("two missing inputs");
    assert_eq!(failure.steps.len(), 4);
    assert_eq!(failure.error.node(), Some("end"));
    assert_eq!(failure.error.step(), None);
    assert_eq!(
        failure.error.join(),
        Some(&Join::Missing(vec!["third".into(), "right".into()]))
    );
    Ok(())
}

#[test]
fn branches_and_join_borrow_one_variable_budget() -> Result<(), Error> {
    let vars: Vars = serde_json::from_value(json!({"variables":{"id":"A".repeat(1024)}})).unwrap();
    let mut limits = Limits::default();
    limits.run.max_vars_bytes = serde_json::to_vec(vars.values()).unwrap().len();
    limits.run.max_message_bytes = 64;
    limits.run.max_buffer_bytes = 128;
    let mut registry = Registry::new();
    registry.bind("send", ["next"], |node, message| {
        assert_eq!(node.vars().get("id"), Some(&json!("A".repeat(1024))));
        Box::pin(async move { Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)])) })
    })?;
    registry.bind("end", [], |node, message| {
        assert_eq!(node.vars().get("id"), Some(&json!("A".repeat(1024))));
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let runner = Runner::build_with(graph(), &registry, limits)?;
    for width in [1, 2] {
        let options = Options::new().with_concurrency(width.try_into().unwrap());
        let output = pollster::block_on(runner.run_with((vars.clone(), Message::new(1)), options))?;
        assert_eq!(output.stats().steps, 4);
        assert_eq!(
            output.completions()[0].message(),
            &Message::new(json!([1, 1]))
        );
    }
    Ok(())
}

#[test]
fn incomplete_join_precedes_final_output_framing() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_output_bytes = 90;
    let runner = build(&graph(), limits)?;
    let error = pollster::block_on(runner.run(Message::new("partial"))).expect_err("missing input");
    assert_eq!(error.code(), Code::Join);
    assert_eq!(error.join(), Some(&Join::Missing(vec!["right".into()])));
    Ok(())
}
