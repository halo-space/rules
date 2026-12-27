use std::io::{self, Write};
use std::sync::atomic::Ordering;

use rules::observer::{Collector, Event};
use rules::{Compiler, Fact, Limits, error::Code};
use serde_json::json;

use super::{build, item, limits};

/// End offset of each write made by the public record's JSON encoder.
#[derive(Default)]
struct Writes(Vec<usize>);

impl Writes {
    fn records(&mut self, decision: &rules::Decision) -> (usize, usize) {
        let record = &decision.matched[0];
        serde_json::to_writer(&mut *self, record).unwrap();
        let selected = *self.0.last().unwrap();
        let first = match (
            decision.commands.as_slice(),
            decision.events.as_slice(),
            decision.updates.as_slice(),
        ) {
            ([a, b], [], []) => {
                assert_eq!(record.bindings, a.bindings);
                self.pair(a, b)
            }
            ([], [a, b], []) => self.pair(a, b),
            ([], [], [a, b]) => self.pair(a, b),
            _ => panic!("expected two actions of the same kind"),
        };
        (selected, first)
    }

    fn pair<T: serde::Serialize>(&mut self, first: &T, second: &T) -> usize {
        serde_json::to_writer(&mut *self, first).unwrap();
        let end = *self.0.last().unwrap();
        serde_json::to_writer(self, second).unwrap();
        end
    }
}

impl Write for Writes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let end = self.0.last().copied().unwrap_or_default() + bytes.len();
        self.0.push(end);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn staged_bytes_match_the_owned_records_at_every_cut() {
    let kind = "row\"雪\\";
    let id = "r\n\"\\界";
    let fact = || Fact::new(kind, "a\t\u{0001}\\\"文", json!({}));
    let commands = json!([
        {"type":"invoke","name":"send\n\""},
        {"type":"invoke","name":"next\\界","args":{}}
    ]);
    let events = json!([
        {"type":"event","event":"send\n\""},
        {"type":"event","event":"next\\界","payload":{}}
    ]);
    let updates = json!([
        {"type":"assign","target":"only.copy","value":"[only.id,only.type,7]"},
        {"type":"assign","target":"only.copy[2]","value":"only.copy[0]"}
    ]);
    let one = json!([{"type":kind,"as":"only"}]);
    for (when, actions) in [
        (
            json!([{"type":"absent","as":"missing","mode":"not"}]),
            &commands,
        ),
        (one.clone(), &commands),
        (
            json!([{"type":kind,"as":"z"},{"type":kind,"as":"a10"},{"type":kind,"as":"a1"}]),
            &commands,
        ),
        (one.clone(), &updates),
        (one, &events),
    ] {
        let rule = json!({"schemaVersion":"1.0","id":"test","rules":[{
            "id":id,"when":when,"then":actions
        }]});
        let engine = |bytes| {
            let mut limits = Limits::default();
            limits.run.max_decision_bytes = bytes;
            Compiler::with_limits(limits).compile(rule.clone()).unwrap()
        };
        let decision = engine(usize::MAX).execute(fact()).unwrap();
        let mut writes = Writes::default();
        let (selected, first) = writes.records(&decision);
        let mut start = 0;
        for end in writes.0 {
            for limit in start..end {
                let error = engine(limit).execute(fact()).unwrap_err();
                assert_eq!(error.rule_id(), Some(id));
                assert_eq!(
                    error.path(),
                    if limit < selected {
                        None
                    } else if limit < first {
                        Some("rules[0].then[0]")
                    } else {
                        Some("rules[0].then[1]")
                    }
                );
                assert_eq!(error.location().unwrap().path(), "decision bytes");
                assert_eq!(
                    error.message(),
                    format!("decision bytes limit exceeded: maximum {limit}, attempted {end}")
                );
            }
            start = end;
        }

        // All staged records fit exactly. Only the final framing should fail.
        let mut log = Collector::new();
        let error = engine(start)
            .execute_with_observer(fact(), &mut log)
            .unwrap_err();
        assert_eq!(error.rule_id(), None);
        assert!(matches!(
            log.events(),
            [
                Event::Start { .. },
                Event::Hit { .. },
                Event::Action {
                    action_index: 0,
                    ..
                },
                Event::Action {
                    action_index: 1,
                    ..
                },
                Event::Error { .. }
            ]
        ));
        let full = serde_json::to_vec(&decision).unwrap().len();
        assert_eq!(engine(full).execute(fact()).unwrap(), decision);
        assert_eq!(
            engine(full - 1).execute(fact()).unwrap_err().rule_id(),
            None
        );
    }
}

#[test]
fn a_rejected_hit_preserves_selection_order_and_earlier_actions() {
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 256;
    let engine = Compiler::with_limits(limits)
        .compile(json!({
            "schemaVersion":"1.0","id":"shop","rules":[
                {"id":"large","when":[{"type":"large","as":"z"},{"type":"large","as":"a"}],
                 "then":[{"type":"assign","target":"a.total","value":"1 / 0"}]},
                {"id":"small","rank":2,"when":[{"type":"order","as":"o"}],
                 "then":[{"type":"event","event":"ready"}]},
                {"id":"last","rank":-1,"when":[{"type":"order","as":"o"}],"then":[]}
            ]
        }))
        .unwrap();
    let facts = || {
        vec![
            item("normal"),
            Fact::new("large", "x".repeat(256 * 1024), json!({})),
        ]
    };
    let mut log = Collector::new();
    let error = engine.execute_with_observer(facts(), &mut log).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.location().unwrap().path(), "decision bytes");
    assert_eq!(error.rule_id(), Some("large"));
    assert_eq!(error.path(), None);
    assert_eq!(engine.execute(facts()).unwrap_err(), error);
    assert_eq!(*engine.explain(facts()).unwrap_err().error, error);
    assert!(matches!(log.events(), [
        Event::Start {..}, Event::Hit {rule_id: a}, Event::Hit {rule_id: b},
        Event::Hit {rule_id: c}, Event::Action {rule_id: done, action_index: 0},
        Event::Error {message}
    ] if a.as_ref() == "small" && b.as_ref() == "large" && c.as_ref() == "last" && done == a && message == &error.to_string()));
}

#[test]
fn later_identities_cannot_mask_an_earlier_action_error() {
    let mut limits = limits(1);
    limits.run.max_decision_bytes = 256;
    let (engine, _) = build(
        &limits,
        &[json!({"type":"assign","target":"o.total","value":"1 / 0"})],
    );
    let mut log = Collector::new();
    let error = engine
        .execute_with_observer(vec![item("first"), item(&"x".repeat(1024))], &mut log)
        .unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.path(), Some("rules[0].then[0]"));
    assert!(matches!(
        log.events(),
        [
            Event::Start { .. },
            Event::Hit { .. },
            Event::Hit { .. },
            Event::Error { .. }
        ]
    ));
}

#[test]
fn command_count_then_identity_precede_argument_evaluation() {
    for (count, resource) in [(0, "commands"), (1, "decision bytes")] {
        let mut limits = limits(count);
        limits.run.max_decision_bytes = 1200;
        let (engine, calls) = build(
            &limits,
            &[json!({
                "type":"invoke","name":"save","args":{"v":"{{touch()}}"}
            })],
        );
        let mut log = Collector::new();
        let error = engine
            .execute_with_observer(item(&"x".repeat(1024)), &mut log)
            .unwrap_err();
        assert_eq!(error.rule_id(), Some("price"));
        assert_eq!(error.path(), Some("rules[0].then[0]"));
        assert_eq!(error.location().unwrap().path(), resource);
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert!(matches!(
            log.events(),
            [Event::Start { .. }, Event::Hit { .. }, Event::Error { .. }]
        ));
    }
}

#[test]
fn the_second_command_pays_for_its_identity_before_calling_the_host() {
    let actions = [
        json!({"type":"invoke","name":"start"}),
        json!({"type":"invoke","name":"finish","args":{"qty":"{{touch()}}"}}),
    ];
    let (engine, _) = build(&limits(2), &actions);
    let mut result = engine.execute(item("item")).unwrap();
    result.commands[1].args = json!({});
    let bytes = serde_json::to_vec(&result.matched[0]).unwrap().len()
        + result
            .commands
            .iter()
            .map(|c| serde_json::to_vec(c).unwrap().len())
            .sum::<usize>();

    for (count, resource) in [(1, "commands"), (2, "decision bytes")] {
        let mut limits = limits(count);
        limits.run.max_decision_bytes = bytes - 1;
        let (engine, calls) = build(&limits, &actions);
        let mut log = Collector::new();
        let error = engine
            .execute_with_observer(item("item"), &mut log)
            .unwrap_err();
        assert_eq!(error.path(), Some("rules[0].then[1]"));
        assert_eq!(error.location().unwrap().path(), resource);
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
