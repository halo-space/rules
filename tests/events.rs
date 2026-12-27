use rules::{Compiler, Decision, Engine, Fact, Limits, error::Code};
use serde_json::json;

fn item() -> Fact {
    Fact::new("order", "a", json!({}))
}

#[test]
fn same_name_events_preserve_their_rule_and_count_toward_the_output_limit()
-> Result<(), Box<dyn std::error::Error>> {
    let source = json!({"schemaVersion":"1.0","id":"events","rules":(["low","high"].map(|id| json!({
        "id":id, "when":[{"type":"order","as":"o"}],
        "then":[{"type":"event","event":"notify","payload":{"a":1}}]
    })))});
    let decision = Engine::build(source.clone())?.execute(item())?;
    let value = serde_json::to_value(&decision)?;
    assert_eq!(
        value["events"],
        json!([
            {"ruleId":"low","name":"notify","payload":{"a":1}},
            {"ruleId":"high","name":"notify","payload":{"a":1}}
        ])
    );
    assert_eq!(serde_json::from_value::<Decision>(value)?, decision);
    let bytes = serde_json::to_vec(&decision)?.len();
    let run = |max_decision_bytes| {
        let mut limits = Limits::default();
        limits.run.max_decision_bytes = max_decision_bytes;
        Compiler::with_limits(limits)
            .compile(source.clone())?
            .execute(item())
    };
    assert_eq!(run(bytes)?, decision);
    assert_eq!(
        run(bytes - 1).expect_err("one byte short").code(),
        Code::ResourceLimitExceeded
    );
    Ok(())
}

#[test]
fn event_source_is_reserved_before_running_the_template() -> Result<(), rules::Error> {
    let id = "x".repeat(200);
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 400;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("later", 0, |_| {
        panic!("ruleId must exhaust the remaining budget before rendering")
    })?;
    let engine = compiler.compile(json!({"schemaVersion":"1.0","id":"events","rules":[{
        "id":id,"when":[{"type":"order","as":"o"}],
        "then":[{"type":"event","event":"notify","payload":{"value":"{{later()}}"}}]
    }]}))?;
    let error = engine
        .execute(item())
        .expect_err("event envelope too large");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("rules[0].then[0]"));
    Ok(())
}

#[test]
fn empty_events_keep_rank_and_action_order() -> Result<(), Box<dyn std::error::Error>> {
    use rules::observer::{Collector, Event};

    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"events","rules":[
        {"id":"low","when":[{"type":"order","as":"o"}],"then":[
            {"type":"event","event":"done","payload":{}}
        ]},
        {"id":"high","rank":3,"when":[{"type":"order","as":"o"}],"then":[
            {"type":"event","event":"start"},
            {"type":"assign","target":"o.qty","value":"7"},
            {"type":"event","event":"start","payload":{}},
            {"type":"invoke","name":"save","args":{}},
            {"type":"event","event":"priced","payload":{"items":[{},"{{o.qty}}"]}}
        ]}
    ]}))?;
    let plan = engine.inspect();
    let actions = &plan.rules[1].actions;
    assert_eq!(actions[0], actions[2]);

    let mut log = Collector::new();
    let result = engine.execute_with_observer(item(), &mut log)?;
    assert_eq!(result.stats.events, 4);
    assert_eq!(result.stats.actions, 6);
    assert_eq!(result.commands[0].args, json!({}));
    assert_eq!(
        serde_json::to_string(&result.events)?,
        concat!(
            r#"[{"ruleId":"high","name":"start","payload":{}},"#,
            r#"{"ruleId":"high","name":"start","payload":{}},"#,
            r#"{"ruleId":"high","name":"priced","payload":{"items":[{},7]}},"#,
            r#"{"ruleId":"low","name":"done","payload":{}}]"#
        )
    );
    let [
        Event::Start { .. },
        Event::Hit { rule_id: high },
        Event::Hit { rule_id: low },
        completed @ ..,
        Event::Complete { stats },
    ] = log.events()
    else {
        panic!("unexpected observer sequence")
    };
    assert_eq!((high.as_ref(), low.as_ref()), ("high", "low"));
    assert_eq!(stats, &result.stats);
    assert_eq!(completed.len(), 6);
    for (event, (id, index)) in completed
        .iter()
        .zip((0..5).map(|i| (high, i)).chain([(low, 0)]))
    {
        assert!(
            matches!(event, Event::Action { rule_id, action_index } if rule_id == id && *action_index == index)
        );
    }
    Ok(())
}

#[test]
fn invalid_template_roots_keep_their_field_paths() {
    for (mut action, field) in [
        (json!({"type":"event","event":"start"}), "payload"),
        (json!({"type":"invoke","name":"save"}), "args"),
    ] {
        for invalid in [json!(null), json!([]), json!(false)] {
            action[field] = invalid;
            let error = Engine::build(json!({"schemaVersion":"1.0","id":"events","rules":[{
                "id":"price","when":[{"type":"order","as":"o"}],"then":[action]
            }]}))
            .unwrap_err();
            assert_eq!(error.code(), Code::InvalidSchema);
            assert_eq!(error.rule_id(), Some("price"));
            assert_eq!(error.path().unwrap(), format!("rules[0].then[0].{field}"));
        }
    }
}
