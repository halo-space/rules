use std::sync::atomic::Ordering;

use rules::observer::{Collector, Event};
use serde_json::json;

use super::{actions, build, denied, item, limits};

#[test]
fn zero_slots_skip_direct_and_lazy_callbacks_in_every_mode() {
    for expr in ["touch()", "amount"] {
        for (name, action) in actions(expr) {
            let (engine, calls) = build(&limits(0), &[action]);
            engine.check(item("a")).expect("admission only");
            let mut log = Collector::new();
            let error = engine
                .execute_with_observer(item("a"), &mut log)
                .expect_err("no slot");
            denied(&error, name, 1);
            assert_eq!(engine.execute(item("a")), Err(error.clone()));
            assert_eq!(*engine.explain(item("a")).unwrap_err().error, error);
            assert_eq!(calls.load(Ordering::Relaxed), 0, "{name}: {expr}");
            assert!(matches!(
                log.events(),
                [Event::Start { .. }, Event::Hit { .. }, Event::Error { .. }]
            ));
        }
    }
}

#[test]
fn only_the_first_hit_can_use_the_last_slot() {
    for (name, action) in actions("touch()") {
        let (engine, calls) = build(&limits(1), &[action]);
        let mut log = Collector::new();
        let error = engine
            .execute_with_observer(vec![item("a"), item("b")], &mut log)
            .expect_err("second hit has no slot");
        denied(&error, name, 2);
        assert_eq!(calls.load(Ordering::Relaxed), 1, "{name}");
        assert_eq!(
            log.events(),
            [
                Event::Start {
                    rule_set_id: "shop".into(),
                    fact_count: 2
                },
                Event::Hit {
                    rule_id: "price".into()
                },
                Event::Hit {
                    rule_id: "price".into()
                },
                Event::Action {
                    rule_id: "price".into(),
                    action_index: 0
                },
                Event::Error {
                    message: error.to_string()
                },
            ]
        );
    }
}

#[test]
fn each_kind_has_its_own_slot_and_each_batch_item_starts_fresh() {
    let (engine, calls) = build(
        &limits(1),
        &[
            json!({"type":"assign","target":"o.total","value":"amount"}),
            json!({"type":"event","event":"priced","payload":{"total":"{{o.total}}"}}),
            json!({"type":"invoke","name":"save","args":{"total":"{{o.total}}"}}),
        ],
    );
    let mut batch = engine.batch([vec![item("a")], vec![item("a"), item("b")], vec![item("a")]]);
    let first = batch.next().unwrap().expect("one slot each");
    let stats = first.stats;
    assert_eq!(
        (stats.actions, stats.updates, stats.events, stats.commands),
        (3, 1, 1, 1)
    );
    assert_eq!(first.facts[0].data["total"], 7);
    assert_eq!(first.events[0].payload["total"], 7);
    assert_eq!(first.commands[0].args["total"], 7);
    denied(
        &batch.next().unwrap().expect_err("second update"),
        "updates",
        2,
    );
    assert_eq!(batch.next(), Some(Ok(first)));
    assert_eq!(calls.load(Ordering::Relaxed), 3);
}

#[test]
fn a_full_command_list_only_stops_work_at_the_command() {
    let mut config = limits(2);
    config.run.max_commands = 0;
    let [assign, event, invoke] = actions("touch()").map(|(_, action)| action);
    let (engine, calls) = build(&config, &[assign, event.clone(), invoke, event]);
    let error = engine.execute(item("a")).expect_err("command denied");
    assert_eq!(error.location().expect("limit").path(), "commands");
    assert_eq!(error.path(), Some("rules[0].then[2]"));
    assert_eq!(calls.load(Ordering::Relaxed), 2);
}
