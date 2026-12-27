use std::sync::atomic::Ordering;

use rules::{
    Fact, Limits,
    error::Code,
    observer::{Collector, Event},
};
use serde_json::json;

use super::build;

#[test]
fn rejected_values_stop_at_the_first_field_without_an_action_callback() {
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 1024;
    let start = json!({"type":"event","event":"start"});
    let last = json!({"type":"assign","target":"o.done","value":"touch()"});
    for (action, suffix) in [
        (
            json!({"type":"assign","target":"o.copy","value":"o.src"}),
            "",
        ),
        (
            json!({"type":"event","event":"copy","payload":{"bad.key":["{{o.src}}","{{touch()}}"]}}),
            r#".payload["bad.key"][0]"#,
        ),
        (
            json!({"type":"event","event":"text","payload":{"x":"text={{o.src}}{{touch()}}"}}),
            ".payload.x",
        ),
        (
            json!({"type":"invoke","name":"save","args":{"x":["{{[o.src,o.src]}}"]}}),
            ".args.x[0]",
        ),
    ] {
        let (engine, calls) = build(&limits, &[start.clone(), action, last.clone()]);
        let mut log = Collector::new();
        let input = Fact::new("order", "a", json!({"src":"雪".repeat(1024)}));
        let error = engine.execute_with_observer(input, &mut log).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.rule_id(), Some("price"));
        assert_eq!(error.path().unwrap(), format!("rules[0].then[1]{suffix}"));
        assert_eq!(error.location().unwrap().path(), "decision bytes");
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert!(matches!(
            log.events(),
            [
                Event::Start { .. },
                Event::Hit { .. },
                Event::Action {
                    action_index: 0,
                    ..
                },
                Event::Error { .. }
            ]
        ));
    }
}

#[test]
fn evaluation_precedes_target_checks_which_precede_record_bytes() {
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 128;
    for target in ["o.absent.x", "o.src.x", "o.rows[1]"] {
        for (expr, code) in [
            ("1 / 0", Code::ExpressionEvaluation),
            ("o.src", Code::ActionTargetNotFound),
        ] {
            let action = json!({"type":"assign","target":target,"value":expr});
            let (engine, _) = build(&limits, &[action]);
            let input = Fact::new("order", "a", json!({"src":"x".repeat(2048),"rows":[1]}));
            let error = engine.execute(input).unwrap_err();
            assert_eq!(error.code(), code);
            assert_eq!(error.path(), Some("rules[0].then[0]"));
        }
    }
}

#[test]
fn overlapping_writes_preserve_snapshots_and_are_visible_to_later_actions() {
    let (engine, calls) = build(
        &Limits::default(),
        &[
            json!({"type":"assign","target":"o.obj.copy","value":"o.obj"}),
            json!({"type":"assign","target":"o.rows[0]","value":"o.rows[1]"}),
            json!({"type":"event","event":"seen","payload":{"old":"{{o.obj}}","row":"{{o.rows[0]}}"}}),
            json!({"type":"assign","target":"o.obj.copy","value":"[amount,amount]"}),
            json!({"type":"invoke","name":"save","args":{"new":"{{o.obj.copy}}"}}),
        ],
    );
    let input = Fact::new("order", "a", json!({"obj":{"a":1},"rows":[0,{"b":2}]}));
    let result = engine.execute(input).unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    assert_eq!(result.updates[0].value, json!({"a":1}));
    assert_eq!(result.updates[1].value, json!({"b":2}));
    assert_eq!(
        result.events[0].payload,
        json!({"old":{"a":1,"copy":{"a":1}},"row":{"b":2}})
    );
    assert_eq!(result.updates[2].value, json!([7, 7]));
    assert_eq!(result.commands[0].args, json!({"new":[7,7]}));
    assert_eq!(result.facts[0].data["obj"]["copy"], json!([7, 7]));
}
