use rules::observer::{Collector, Event};
use rules::{Compiler, Engine, Error, Fact, Limits, error::Code, fact::Input};
use serde_json::{Value, json};

fn order() -> Fact {
    Fact::new("order", "a", json!({"amount":12}))
}

fn source() -> Value {
    json!({"schemaVersion":"1.0","id":"orders","rules":[
        {"id":"low","when":[{"type":"order","as":"o"}],
         "then":[{"type":"invoke","name":"save","args":{"net":"{{o.net}}"}}]},
        {"id":"high","rank":5,"when":[{"type":"order","as":"o"}],
         "then":[{"type":"assign","target":"o.net","value":"o.amount - 2"},
                 {"type":"event","event":"priced","payload":{"net":"{{o.net}}"}}]}
    ]})
}

fn failure(engine: &Engine) -> (Error, Vec<Event>) {
    let mut observer = Collector::new();
    let error = engine
        .execute_with_observer(order(), &mut observer)
        .expect_err("failed run");
    assert_eq!(engine.execute(order()).expect_err("plain run"), error);
    assert_eq!(
        *engine.explain(order()).expect_err("explained run").error,
        error
    );
    let mut events = observer.events().to_vec();
    assert_eq!(
        events.pop(),
        Some(Event::Error {
            message: error.to_string()
        })
    );
    (error, events)
}

#[test]
fn rejected_inputs_do_not_start_observation() -> Result<(), Error> {
    struct Invalid;
    impl Input for Invalid {
        fn into_facts(self) -> Result<Vec<Fact>, Error> {
            Err(Error::new(Code::InvalidFact, "conversion"))
        }
    }
    let mut limits = Limits::default();
    limits.run.max_facts = 1;
    let engine = Compiler::with_limits(limits).compile(source())?;
    let mut observer = Collector::new();
    let error = engine
        .execute_with_observer(Invalid, &mut observer)
        .expect_err("conversion");
    assert_eq!(error.path(), Some("facts"));
    assert_eq!(engine.check(Invalid), Err(error.clone()));
    assert_eq!(engine.check_batch([Invalid]).next(), Some(Err(error)));
    let error = engine
        .execute_with_observer(vec![order(), order()], &mut observer)
        .expect_err("count before duplicate");
    assert_eq!(error.location().expect("budget").path(), "facts");
    assert_eq!(observer.events(), []);
    Ok(())
}

#[test]
fn matching_and_policy_fail_before_hit_notifications() -> Result<(), Error> {
    let mut input = source();
    input["policy"] = json!("unique");
    let (error, events) = failure(&Engine::build(input.clone())?);
    assert_eq!(error.code(), Code::PolicyConflict);
    assert!(matches!(events.as_slice(), [Event::Start { .. }]));
    input["rules"][1]["when"][0]["where"] = json!("1 / 0 > 0");
    let (error, events) = failure(&Engine::build(input)?);
    assert_eq!(error.path(), Some("rules[1].when[0].where"));
    assert!(matches!(events.as_slice(), [Event::Start { .. }]));
    Ok(())
}

#[test]
fn hits_precede_actions_and_failed_actions_are_not_reported() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_events = 0;
    let engine = Compiler::with_limits(limits).compile(source())?;
    let (error, events) = failure(&engine);
    assert_eq!(error.location().expect("event count").path(), "events");
    assert_eq!(error.path(), Some("rules[1].then[1]"));
    assert_eq!(
        events,
        [
            Event::Start {
                rule_set_id: "orders".into(),
                fact_count: 1
            },
            Event::Hit {
                rule_id: "high".into()
            },
            Event::Hit {
                rule_id: "low".into()
            },
            Event::Action {
                rule_id: "high".into(),
                action_index: 0
            },
        ]
    );
    Ok(())
}

#[test]
fn only_a_fully_accounted_decision_can_complete() -> Result<(), Box<dyn std::error::Error>> {
    let build = |max_decision_bytes| {
        let mut limits = Limits::default();
        limits.run.max_decision_bytes = max_decision_bytes;
        Compiler::with_limits(limits).compile(source())
    };
    let plain = Engine::build(source())?.execute(order())?;
    let size = serde_json::to_vec(&plain)?.len();
    let mut log = Collector::new();
    let decision = build(size)?.execute_with_observer(order(), &mut log)?;
    assert_eq!(decision, plain);
    let stats = decision.stats;
    assert_eq!(stats.selected, decision.matched.len());
    assert_eq!(stats.events, decision.events.len());
    assert_eq!(stats.commands, decision.commands.len());
    assert_eq!(stats.updates, decision.updates.len());
    assert_eq!(stats.actions, 3);
    assert_eq!(decision.commands[0].args["net"], 10);
    assert_eq!(log.events().last(), Some(&Event::Complete { stats }));
    let (err, before) = failure(&build(size - 1)?);
    assert_eq!(
        err.location().expect("output limit").path(),
        "decision bytes"
    );
    assert_eq!(before, &log.events()[..log.events().len() - 1]);
    Ok(())
}

#[test]
fn diagnostics_share_the_same_committed_counts() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine::build(source())?;
    let facts = || vec![order(), Fact::new("order", "b", json!({"amount":20}))];
    let plain = engine.execute(facts())?;
    let mut log = Collector::new();
    let observed = engine.execute_with_observer(facts(), &mut log)?;
    let report = engine.explain(facts())?;
    assert_eq!(plain, observed);
    assert_eq!(plain, report.decision);
    let stats = plain.stats;
    assert_eq!(stats.actions, 6);
    assert_eq!(stats.actions, stats.events + stats.commands + stats.updates);
    assert_eq!(
        stats.hits,
        report.rules.iter().map(|r| r.hits).sum::<usize>()
    );
    assert_eq!(
        stats.selected,
        report.rules.iter().map(|r| r.selected).sum::<usize>()
    );
    assert_eq!(
        log.events()
            .iter()
            .filter(|e| matches!(e, Event::Hit { .. }))
            .count(),
        stats.selected
    );
    assert_eq!(
        log.events()
            .iter()
            .filter(|e| matches!(e, Event::Action { .. }))
            .count(),
        stats.actions
    );
    assert_eq!(log.events().last(), Some(&Event::Complete { stats }));
    Ok(())
}

#[cfg(feature = "tracing")]
#[test]
fn tracing_adapter_preserves_the_decision() -> Result<(), Error> {
    let engine = Engine::build(source())?;
    let decision = engine.execute(order())?;
    assert_eq!(
        engine.execute_with_observer(order(), &mut rules::observer::Tracing)?,
        decision
    );
    Ok(())
}
