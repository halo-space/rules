use rules::{
    Compiler, Engine, Error, Fact, Limits, Policy, Stats,
    error::Code,
    observer::{Collector, Event},
};
use serde_json::{Value, json};

fn facts() -> Vec<Fact> {
    ["z", "a"].map(|id| Fact::new("item", id, json!({}))).into()
}

fn rule(id: &str, rank: i32) -> Value {
    json!({"id":id, "rank":rank, "when":[{"type":"item","as":"i"}],
        "then":[{"type":"event","event":"seen","payload":{"id":"{{i.id}}"}}]})
}

#[test]
fn ties_follow_rule_then_binding_order() -> Result<(), Box<dyn std::error::Error>> {
    let mut off = rule("off", i32::MAX);
    off["enabled"] = json!(false);
    let mut source = json!({"schemaVersion":"1.0","id":"ties","rules":[
        rule("low", i32::MIN),rule("top-z", i32::MAX),off,
        rule("middle", -1),rule("top-a", i32::MAX)
    ]});
    let order = [
        ("top-z", "z"),
        ("top-z", "a"),
        ("top-a", "z"),
        ("top-a", "a"),
        ("middle", "z"),
        ("middle", "a"),
        ("low", "z"),
        ("low", "a"),
    ];
    for (policy, selected) in [(Policy::All, 8), (Policy::First, 1), (Policy::Priority, 4)] {
        source["policy"] = json!(policy);
        let engine = Engine::build(source.clone())?;
        let mut observer = Collector::new();
        let decision = engine.execute_with_observer(facts(), &mut observer)?;
        let report = engine.explain(facts())?;
        assert_eq!(engine.execute(facts())?, decision);
        assert_eq!(report.decision, decision);
        let expected = &order[..selected];
        assert_eq!(
            decision.stats,
            Stats {
                rules: 4,
                patterns: 4,
                visits: 8,
                bindings: 8,
                hits: 8,
                selected,
                actions: selected,
                events: selected,
                ..Stats::default()
            }
        );
        for row in &report.rules {
            assert_eq!(row.hits, if row.id == "off" { 0 } else { 2 });
            assert_eq!(
                row.selected,
                expected.iter().filter(|(id, _)| *id == row.id).count()
            );
        }
        let events = observer.events();
        assert_eq!(events.len(), 2 + 2 * selected);
        assert!(matches!(events[0], Event::Start { .. }));
        for (n, &(id, item)) in expected.iter().enumerate() {
            assert_eq!(decision.matched[n].rule_id, id);
            assert_eq!(decision.matched[n].bindings["i"].id, item);
            assert_eq!(decision.events[n].rule_id, id);
            assert_eq!(decision.events[n].payload["id"], item);
            assert_eq!(events[n + 1], Event::Hit { rule_id: id.into() });
            assert_eq!(
                events[n + 1 + selected],
                Event::Action {
                    rule_id: id.into(),
                    action_index: 0
                }
            );
        }
        assert_eq!(
            events.last(),
            Some(&Event::Complete {
                stats: decision.stats
            })
        );
    }
    Ok(())
}

fn rejection(engine: &Engine) -> Error {
    let mut observer = Collector::new();
    let error = engine
        .execute_with_observer(facts(), &mut observer)
        .unwrap_err();
    assert_eq!(engine.execute(facts()).unwrap_err(), error);
    let failure = engine.explain(facts()).unwrap_err();
    assert_eq!(*failure.error, error);
    assert_eq!(failure.steps.len(), 2);
    assert!(matches!(
        observer.events(),
        [Event::Start { .. }, Event::Error { .. }]
    ));
    error
}

#[test]
fn matching_and_limits_precede_selection_and_actions() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_hits = 3;
    limits.run.max_events = 0;
    let compiler = Compiler::with_limits(limits);
    for policy in [Policy::First, Policy::Unique, Policy::Priority, Policy::All] {
        let mut source = json!({"schemaVersion":"1.0","id":"precedence","policy":policy,
            "rules":[rule("winner", i32::MAX),rule("later", i32::MIN)]});
        let limit = rejection(&compiler.compile(source.clone())?);
        assert_eq!(limit.code(), Code::ResourceLimitExceeded);
        assert_eq!(limit.location().unwrap().path(), "hits");
        assert_eq!(limit.rule_id(), Some("later"));

        if policy == Policy::Unique {
            let mut exact = limits;
            exact.run.max_hits = 4;
            let conflict = rejection(&Compiler::with_limits(exact).compile(source.clone())?);
            assert_eq!(conflict.code(), Code::PolicyConflict);
            assert_eq!(
                conflict.message(),
                "unique hit policy expected at most one hit, got 4"
            );
        }
        source["rules"][1]["when"][0]["where"] = json!("1 / 0 > 0");
        let error = rejection(&compiler.compile(source)?);
        assert_eq!(error.code(), Code::ExpressionEvaluation);
        assert_eq!(error.path(), Some("rules[1].when[0].where"));
        assert_eq!(error.rule_id(), Some("later"));
    }
    Ok(())
}

#[test]
fn zero_and_one_hit_are_valid_for_every_policy() -> Result<(), Error> {
    for policy in [Policy::All, Policy::First, Policy::Priority, Policy::Unique] {
        let engine = Engine::build(
            json!({"schemaVersion":"1.0","id":"boundary","policy":policy,
            "rules":[rule("single", i32::MIN)]}),
        )?;
        let empty = engine.execute(Vec::<Fact>::new())?;
        assert_eq!((empty.stats.hits, empty.stats.selected), (0, 0));
        let one = engine.execute(Fact::new("item", "a", json!({})))?;
        assert_eq!((one.stats.hits, one.stats.selected), (1, 1));
        assert_eq!(one.matched[0].bindings["i"].id, "a");
    }
    Ok(())
}
