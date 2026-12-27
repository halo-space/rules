use std::sync::Arc;

use rules::observer::{Collector, Event};
use rules::{Compiler, Engine, Error, Fact, Limits, Observer};
use serde_json::json;

fn order(id: usize) -> Fact {
    Fact::new("order", id.to_string(), json!({}))
}

#[test]
fn rejected_selection_reports_every_hit_with_one_id() -> Result<(), Error> {
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 16;
    let id = "r".repeat(64 * 1024);
    let engine = Compiler::with_limits(limits).compile(json!({
        "schemaVersion":"1.0","id":"shop","rules":[{
            "id":id,"when":[{"type":"order","as":"o"}],"then":[]
        }]
    }))?;
    let facts = || (0..512).map(order).collect::<Vec<_>>();
    let mut log = Collector::new();
    let error = engine.execute_with_observer(facts(), &mut log).unwrap_err();
    assert_eq!(error, engine.execute(facts()).unwrap_err());
    assert_eq!(error.location().unwrap().path(), "decision bytes");
    let [
        Event::Start {
            fact_count: 512, ..
        },
        hits @ ..,
        Event::Error { message },
    ] = log.events()
    else {
        panic!("a rejected selection must report start, hits and one error");
    };
    assert_eq!(message, &error.to_string());
    assert_eq!(hits.len(), 512);
    let expected = engine.inspect().rules[0].id;
    assert_eq!(expected, id);
    for event in hits {
        let Event::Hit { rule_id } = event else {
            panic!("no action may precede selection admission");
        };
        assert!(std::ptr::eq(rule_id.as_ref(), expected));
    }
    Ok(())
}

#[test]
fn each_rule_keeps_its_id_across_phases_and_runs() -> Result<(), Error> {
    let rule = |id| {
        json!({
            "id":id,"when":[{"type":"order","as":"o"}],
            "then":[{"type":"assign","target":"o.qty","value":"1"},{"type":"event","event":"updated"}]
        })
    };
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"shop","rules":[rule("first"),rule("last")]
    }))?;
    let mut log = Collector::new();
    for _ in 0..2 {
        let observed = engine.execute_with_observer(order(1), &mut log)?;
        assert_eq!(observed, engine.execute(order(1))?);
    }
    let saved = log.events()[3].clone();
    let Event::Action { rule_id: first, .. } = &saved else {
        panic!("both selected hits precede actions");
    };
    assert_eq!(log.events().len(), 16);
    for run in log.events().as_chunks::<8>().0 {
        let [
            Event::Start { .. },
            Event::Hit { rule_id: a },
            Event::Hit { rule_id: b },
            Event::Action {
                rule_id: a0,
                action_index: 0,
            },
            Event::Action {
                rule_id: a1,
                action_index: 1,
            },
            Event::Action {
                rule_id: b0,
                action_index: 0,
            },
            Event::Action {
                rule_id: b1,
                action_index: 1,
            },
            Event::Complete { .. },
        ] = run
        else {
            panic!("unexpected callback order");
        };
        assert_eq!(b.as_ref(), "last");
        assert!(Arc::ptr_eq(a, first));
        assert!(Arc::ptr_eq(a, a0) && Arc::ptr_eq(a, a1));
        assert!(Arc::ptr_eq(b, b0) && Arc::ptr_eq(b, b1));
    }
    drop(log);
    drop(engine);
    assert_eq!(first.as_ref(), "first");
    Ok(())
}

#[test]
fn borrowed_callbacks_compare_contents_even_when_the_host_reuses_storage() {
    let mut log = Collector::new();
    let mut id = String::from("a");
    log.on_hit(&id);
    log.on_action("a", 0);
    id.replace_range(.., "b");
    log.on_hit(&id);
    let [
        Event::Hit { rule_id: a },
        Event::Action {
            rule_id: action, ..
        },
        Event::Hit { rule_id: b },
    ] = log.events()
    else {
        panic!("expected two hits and an action");
    };
    assert!(Arc::ptr_eq(a, action));
    assert_eq!((a.as_ref(), b.as_ref()), ("a", "b"));
}
