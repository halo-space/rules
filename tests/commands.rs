use std::sync::{Arc, Mutex};

use rules::{Compiler, Error, Fact};
use serde_json::{Value, json};

#[test]
fn each_hit_owns_its_identities_and_reads_current_values() -> Result<(), Error> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&calls);
    let mut compiler = Compiler::new();
    compiler.register("watch", 1, move |args| {
        log.lock().unwrap().push(args[0].clone());
        Ok(args[0].clone())
    })?;
    let engine = compiler.compile(json!({
        "schemaVersion":"1.0","id":"shop","rules":[{
            "id":"save","vars":[{"name":"amount","expression":"watch(a1.qty)"}],
            "when":[{"type":"shop","as":"z"},{"type":"user","as":"a10"},{"type":"item","as":"a1"}],
            "then":[
                {"type":"invoke","name":"before","args":{"qty":"{{amount}}"}},
                {"type":"assign","target":"a1.qty","value":"a1.qty + 1"},
                {"type":"invoke","name":"after","args":{"qty":"{{amount}}"}},
                {"type":"invoke","name":"empty","args":{}},
                {"type":"invoke","name":"done"}
            ]
        }]
    }))?;
    let mut decision = engine.execute(vec![
        Fact::new("shop", "s", json!({})),
        Fact::new("user", "u", json!({})),
        Fact::new("item", "i2", json!({"qty":7})),
        Fact::new("item", "i1", json!({"qty":3})),
    ])?;
    assert_eq!(*calls.lock().unwrap(), [7, 8, 3, 4].map(Value::from));
    assert_eq!(decision.stats.commands, 8);
    assert_eq!(decision.stats.updates, 2);
    assert_eq!(decision.matched.len(), 2);
    for (i, (id, qty)) in [("i2", 7), ("i1", 3)].into_iter().enumerate() {
        let hit = &decision.matched[i];
        let commands = &decision.commands[4 * i..4 * (i + 1)];
        assert_eq!(hit.bindings["a1"].id, id);
        for command in commands {
            assert_eq!(command.rule_id, hit.rule_id);
            assert_eq!(command.bindings, hit.bindings);
        }
        assert_eq!(commands[0].args, json!({"qty":qty}));
        assert_eq!(commands[1].args, json!({"qty":qty + 1}));
        assert_eq!(commands[2].args, json!({}));
        assert_eq!(commands[3].args, json!({}));
    }
    assert_eq!(
        serde_json::to_string(&decision.commands[0]).unwrap(),
        concat!(
            r#"{"name":"before","args":{"qty":7},"ruleId":"save","bindings":{"#,
            r#""a1":{"type":"item","id":"i2"},"a10":{"type":"user","id":"u"},"#,
            r#""z":{"type":"shop","id":"s"}}}"#
        )
    );
    decision.commands[0].bindings.clear();
    assert_eq!(decision.matched[0].bindings.len(), 3);
    assert_eq!(decision.commands[1].bindings, decision.matched[0].bindings);
    Ok(())
}
