use rules::{
    Compiler,
    error::Code,
    observer::{Collector, Event},
};
use serde_json::json;

use super::{actions, build, denied, item, limits};

#[test]
fn counts_precede_expression_and_call_errors() {
    for expr in ["1 / 0", "touch()"] {
        for (name, action) in actions(expr) {
            let mut config = limits(0);
            config.run.max_calls = 0;
            let (engine, _) = build(&config, &[action]);
            let error = engine
                .execute(item("a"))
                .expect_err("count before evaluation");
            denied(&error, name, 1);
        }
    }
}

#[test]
fn counts_precede_target_resolution_and_envelope_sizing() {
    let long = "x".repeat(512);
    for (name, action) in [
        (
            "updates",
            json!({"type":"assign","target":"o.missing.total","value":"1"}),
        ),
        ("events", json!({"type":"event","event":long})),
        ("commands", json!({"type":"invoke","name":long})),
    ] {
        let mut config = limits(0);
        config.run.max_decision_bytes = 160;
        let (engine, _) = build(&config, &[action]);
        let error = engine
            .execute(item("a"))
            .expect_err("count before action work");
        denied(&error, name, 1);
    }
}

#[test]
fn a_later_full_output_does_not_mask_an_earlier_error() {
    let mut config = limits(0);
    config.run.max_updates = 1;
    let (engine, _) = build(
        &config,
        &[
            json!({"type":"assign","target":"o.total","value":"1 / 0"}),
            json!({"type":"event","event":"priced"}),
        ],
    );
    let error = engine.execute(item("a")).expect_err("first action fails");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.path(), Some("rules[0].then[0]"));
    assert!(error.message().contains("division by zero"));

    config.run.max_decision_bytes = 0;
    let (engine, _) = build(&config, &[json!({"type":"event","event":"priced"})]);
    let error = engine
        .execute(item("a"))
        .expect_err("matched record fails first");
    assert_eq!(error.location().unwrap().path(), "decision bytes");
}

#[test]
fn shared_counts_keep_source_indexes_in_policy_order() {
    let engine = Compiler::with_limits(limits(1))
        .compile(json!({
            "schemaVersion":"1.0","id":"shop","rules":[
                {"id":"low","when":[{"type":"order","as":"o"}],"then":[
                    {"type":"event","event":"priced"},
                    {"type":"invoke","name":"save","args":{"n":"{{1 / 0}}"}}
                ]},
                {"id":"high","rank":5,"when":[{"type":"order","as":"o"}],"then":[
                    {"type":"invoke","name":"save"}
                ]}
            ]
        }))
        .expect("valid ranked rules");
    let mut log = Collector::new();
    let error = engine
        .execute_with_observer(item("a"), &mut log)
        .expect_err("command limit");
    assert_eq!(error.rule_id(), Some("low"));
    assert_eq!(error.path(), Some("rules[0].then[1]"));
    assert_eq!(error.location().unwrap().path(), "commands");
    assert!(matches!(log.events(), [
        Event::Start {..}, Event::Hit {..}, Event::Hit {..},
        Event::Action {rule_id: first,action_index:0},
        Event::Action {rule_id: second,action_index:0},
        Event::Error {..}
    ] if first.as_ref() == "high" && second.as_ref() == "low"));
}

#[test]
fn empty_event_count_wins_before_bytes_and_later_templates() {
    let actions = [
        json!({"type":"event","event":"first"}),
        json!({"type":"event","event":"next","payload":{}}),
        json!({"type":"event","event":"last","payload":{"v":"{{touch()}}"}}),
    ];
    let (engine, _) = build(&limits(2), &actions[..2]);
    let decision = engine.execute(item("a")).unwrap();
    let mut bytes = serde_json::to_vec(&decision.matched[0]).unwrap().len();
    for (index, event) in decision.events.iter().enumerate() {
        bytes += serde_json::to_vec(event).unwrap().len();
        for (count, resource, attempted) in [
            (index, "events", index + 1),
            (index + 1, "decision bytes", bytes),
        ] {
            let mut config = limits(count);
            config.run.max_decision_bytes = bytes - 1;
            let (engine, calls) = build(&config, &actions);
            let mut log = Collector::new();
            let error = engine
                .execute_with_observer(item("a"), &mut log)
                .unwrap_err();
            let location = error.location().unwrap();
            assert_eq!(location.phase(), rules::error::Phase::Limit);
            assert_eq!(location.path(), resource);
            assert_eq!(error.code(), Code::ResourceLimitExceeded);
            assert_eq!(error.rule_id(), Some("price"));
            assert_eq!(error.path().unwrap(), format!("rules[0].then[{index}]"));
            assert!(error.message().ends_with(&format!("attempted {attempted}")));
            assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 0);
            let [
                Event::Start { .. },
                Event::Hit { .. },
                completed @ ..,
                Event::Error { .. },
            ] = log.events()
            else {
                panic!("unexpected observer sequence")
            };
            assert_eq!(completed.len(), index);
            for (i, action) in completed.iter().enumerate() {
                assert!(matches!(action, Event::Action { action_index, .. } if *action_index == i));
            }
        }
    }
}
