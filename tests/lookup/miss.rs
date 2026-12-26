use std::sync::{Arc, Mutex};

use rules::{Compiler, Engine, Error, Fact, Limits, Mode, error::Code};
use serde_json::json;

use super::{limit_at, order, user};

const JOIN: &str = "b.owner == a.id && allowed";
const PATTERN: &str = "rules[0].when[1]";

#[derive(Default)]
struct Calls(Arc<Mutex<Vec<String>>>);

impl Calls {
    fn engine(&self, mode: Mode, condition: &str, visits: usize) -> Result<Engine, Error> {
        let mut limits = Limits::default();
        limits.run.max_visits = visits;
        let mut compiler = Compiler::with_limits(limits);
        let log = Arc::clone(&self.0);
        compiler.register("check", 2, move |args| {
            let user = args[0].as_str().expect("user id");
            let order = args[1].as_str().expect("order id");
            log.lock().unwrap().push(format!("{user}:{order}"));
            if order == "bad" {
                return Err("blocked".into());
            }
            Ok(json!(true))
        })?;
        compiler.compile(json!({"schemaVersion":"1.0","id":"miss","rules":[{
            "id":"orders","vars":[{"name":"allowed","expression":"check(a.id, b.id)"}],
            "when":[{"type":"user","as":"a"},
                {"type":"order","as":"b","mode":mode,"where":condition}],
            "then":[]
        }]}))
    }

    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

#[test]
fn empty_buckets_charge_only_construction_and_preserve_later_matches() -> Result<(), Error> {
    let calls = Calls::default();
    let mut input = (0..1024)
        .map(|i| user(&i.to_string(), 1))
        .collect::<Vec<_>>();
    input.push(order("bad", "absent", 1));
    let result = calls
        .engine(Mode::One, JOIN, 1025)?
        .execute(input.clone())?;
    assert_eq!(result.stats.visits, 1025);
    assert_eq!(result.stats.bindings, 1024);
    assert_eq!(result.stats.hits, 0);
    assert_eq!(calls.take(), Vec::<String>::new());
    let error = calls
        .engine(Mode::One, JOIN, 1024)?
        .execute(input)
        .unwrap_err();
    limit_at(&error, "matcher candidate visits", PATTERN);

    let input = vec![
        user("x", 0),
        user("a", 1),
        user("y", 2),
        user("b", 3),
        order("z", "b", 3),
        order("two", "a", 1),
        order("one", "a", 1),
    ];
    let result = calls.engine(Mode::One, JOIN, 10)?.execute(input)?;
    assert_eq!(result.stats.visits, 10);
    assert_eq!(result.stats.hits, 3);
    assert_eq!(calls.take(), ["a:two", "a:one", "b:z"]);
    Ok(())
}

#[test]
fn witnesses_scan_in_order_and_keep_no_candidate_binding() -> Result<(), Error> {
    let calls = Calls::default();
    for (mode, id) in [(Mode::Exists, "a"), (Mode::Not, "b")] {
        let engine = calls.engine(mode, JOIN, 5)?;
        let mut input = vec![user("a", 1), user("b", 1)];
        let empty = engine.execute(input.clone())?;
        assert_eq!(empty.stats.visits, 2);
        assert_eq!(empty.stats.hits, if mode == Mode::Not { 2 } else { 0 });
        assert_eq!(calls.take(), Vec::<String>::new());
        input.extend([order("first", "a", 1), order("bad", "a", 1)]);
        let result = engine.execute(input.clone())?;
        assert_eq!(result.stats.visits, 5);
        assert_eq!(result.matched.len(), 1);
        assert_eq!(result.matched[0].bindings.len(), 1);
        assert_eq!(result.matched[0].bindings["a"].id, id);
        assert_eq!(calls.take(), ["a:first"]);
        input.swap(2, 3);
        let error = engine.execute(input).unwrap_err();
        assert_eq!(error.code(), Code::ExpressionEvaluation);
        assert_eq!(error.path(), Some("rules[0].vars[0].expression"));
        assert_eq!(calls.take(), ["a:bad"]);
    }
    Ok(())
}

#[test]
fn declined_prefix_scans_only_its_row_and_keeps_visit_priority() -> Result<(), Error> {
    let calls = Calls::default();
    let condition = "b.owner == a.id && b.group == a.group && allowed";
    // The missing group on x declines its probe. The first equality skips
    // that read on both candidates. The next prefix uses its bucket again.
    let mut input = vec![
        Fact::new("user", "x", json!({})),
        user("a", 1),
        order("hit", "a", 1),
        order("bad", "other", 1),
    ];
    let engine = calls.engine(Mode::One, condition, 7)?;
    let result = engine.execute(input.clone())?;
    assert_eq!(result.stats.visits, 7);
    assert_eq!(calls.take(), ["a:hit"]);
    input[0] = user("x", 1);
    input[1] = Fact::new("user", "a", json!({}));
    let error = calls
        .engine(Mode::One, condition, 4)?
        .execute(input.clone())
        .unwrap_err();
    limit_at(&error, "matcher candidate visits", PATTERN);
    let error = engine.execute(input).unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.path(), Some("rules[0].when[1].where"));
    assert_eq!(calls.take(), Vec::<String>::new());
    Ok(())
}

#[test]
fn composite_probes_reset_after_declined_and_empty_prefixes() -> Result<(), Error> {
    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"probe","rules":[{
        "id":"orders","vars":[{"name":"valid","expression":"b.group == a.group"}],
        "when":[{"type":"tag","as":"t"},{"type":"user","as":"a"},
            {"type":"order","as":"b","where":
                "b.type == t.id && b.owner == a.id && b.group == a.group && valid"}],
        "then":[]
    }]}))?;
    let facts = vec![
        Fact::new("tag", "order", json!({})),
        user("a", 1),
        Fact::new("user", "b", json!({})),
        user("c", 1),
        user("d", 2),
        order("second", "d", 2),
        order("first", "a", 1),
    ];
    let result = engine.execute(facts)?;
    // One tag, four users, two keys, two hits, two fallback visits for b.
    assert_eq!(result.stats.visits, 11);
    assert_eq!(result.stats.hits, 2);
    let ids = result
        .matched
        .iter()
        .map(|hit| (hit.bindings["a"].id.as_str(), hit.bindings["b"].id.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(ids, [("a", "first"), ("d", "second")]);
    Ok(())
}
