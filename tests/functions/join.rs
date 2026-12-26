use std::sync::{Arc, Mutex};

use rules::{Compiler, Engine, Error, Fact, Limits, error::Code};
use serde_json::json;

#[derive(Default)]
struct Calls(Arc<Mutex<Vec<String>>>);

impl Calls {
    fn engine(&self, mode: &str, condition: &str, max_calls: usize) -> Result<Engine, Error> {
        let mut limits = Limits::default();
        limits.run.max_calls = max_calls;
        let mut compiler = Compiler::with_limits(limits);
        let log = Arc::clone(&self.0);
        compiler.register("mark", 2, move |args| {
            let name = args[0].as_str().expect("label");
            log.lock().expect("log").push(name.to_owned());
            if args[1].is_null() {
                return Err(format!("failed at {name}"));
            }
            Ok(args[1].clone())
        })?;
        compiler.compile(json!({"schemaVersion":"1.0","id":"joins","rules":[
            {"id":"check","when":[
                {"type":"prefix","as":"a"},
                {"type":"row","as":"b","mode":mode,"where":condition}
            ],"then":[]}
        ]}))
    }

    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().expect("log"))
    }
}

const MIXED: &str = "mark('first', b.ok) && mark(a.id, a.open)
    && mark('middle', b.ok) && mark(a.id, a.deep)
    && mark('last', b.last) && mark('unreachable', b.missing)";

fn prefixes() -> Vec<Fact> {
    vec![
        Fact::new("prefix", "A", json!({"open":false})),
        Fact::new("prefix", "B", json!({"open":true,"deep":false})),
        Fact::new("prefix", "C", json!({"open":true,"deep":true})),
        Fact::new("prefix", "D", json!({"open":true,"deep":true})),
        Fact::new("row", "one", json!({"ok":true,"last":false})),
    ]
}

#[test]
fn each_prefix_can_advance_to_a_new_alpha() -> Result<(), Error> {
    let calls = Calls::default();
    let order = ["first", "A", "B", "middle", "B", "C", "C", "last", "D", "D"];
    let engine = calls.engine("one", MIXED, order.len())?;
    let output = engine.execute(prefixes())?;
    assert_eq!(output.matched.len(), 0);
    assert_eq!(output.stats.visits, 8);
    assert_eq!(calls.take(), order);
    assert_eq!(engine.execute(prefixes())?, output);
    assert_eq!(calls.take(), order);

    let limited = calls.engine("one", MIXED, order.len() - 1)?;
    let error = limited.execute(prefixes()).expect_err("last Join denied");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("rules[0].when[1].where"));
    assert_eq!(error.location().expect("limit").path(), "function calls");
    assert_eq!(calls.take(), order[..order.len() - 1]);
    Ok(())
}

#[test]
fn earlier_join_errors_precede_a_cached_rejection() -> Result<(), Error> {
    let calls = Calls::default();
    let engine = calls.engine("one", MIXED, 10)?;
    let mut input = prefixes();
    input[3].data["open"] = json!(null);
    input.push(Fact::new("prefix", "E", json!({"open":null})));
    let error = engine.execute(input).expect_err("D must run before E");
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.rule_id(), Some("check"));
    assert_eq!(error.path(), Some("rules[0].when[1].where"));
    assert!(error.message().contains("failed at D"));
    assert_eq!(
        calls.take(),
        ["first", "A", "B", "middle", "B", "C", "C", "last", "D"]
    );

    let mut single = prefixes();
    single.drain(0..3);
    assert_eq!(engine.execute(single)?.matched.len(), 0);
    assert_eq!(calls.take(), ["first", "D", "middle", "D", "last"]);
    Ok(())
}

#[test]
fn shared_buckets_and_witnesses_reuse_only_reached_candidates() -> Result<(), Error> {
    let calls = Calls::default();
    for mode in ["one", "exists", "not"] {
        let condition = "a.key == b.key && mark(b.id, b.ok) && mark(a.id, a.open)";
        let engine = calls.engine(mode, condition, 4)?;
        let facts = vec![
            Fact::new("prefix", "A", json!({"key":"x","open":true})),
            Fact::new("prefix", "B", json!({"key":"x","open":true})),
            Fact::new("row", "no", json!({"key":"x","ok":false})),
            Fact::new("row", "skip", json!({"key":"y","ok":null})),
            Fact::new("row", "yes", json!({"key":"x","ok":true})),
            Fact::new("row", "later", json!({"key":"y","ok":null})),
        ];
        let result = engine.execute(facts)?;
        assert_eq!(calls.take(), ["no", "yes", "A", "B"]);
        assert_eq!(result.stats.visits, if mode == "one" { 10 } else { 8 });
        assert_eq!(result.stats.hits, if mode == "not" { 0 } else { 2 });
        if mode == "one" {
            assert_eq!(result.matched[0].bindings["b"].id, "yes");
            assert_eq!(result.matched[1].bindings["b"].id, "yes");
        }
    }
    Ok(())
}
