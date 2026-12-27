use rules::{Compiler, Engine, Error, Fact, Limits, Policy, Stats, error::Code};
use serde_json::{Value, json};

#[path = "bindings/total.rs"]
mod total;

fn prefix() -> Vec<Value> {
    let mut patterns = vec![json!({"type":"root","as":"z"})];
    patterns.extend(
        (0..63)
            .rev()
            .map(|i| json!({"type":"extra","as":format!("p{i}")})),
    );
    patterns
}

fn definition(policy: Policy) -> Value {
    let mut patterns = prefix();
    patterns.extend([
        json!({"type":"item","as":"i","where":"i.active"}),
        json!({"type":"check","as":"w","mode":"exists","where":"w.owner == z.id"}),
        json!({"type":"blocked","as":"b","mode":"not"}),
        json!({"type":"result","as":"a","where":"a.owner == z.id && a.item == i.id"}),
    ]);
    json!({"schemaVersion":"1.0","id":"wide","policy":policy,"rules":[{
        "id":"select","when":patterns,"then":[
            {"type":"assign","target":"z.last","value":"a.id"},
            {"type":"invoke","name":"save","args":{"last":"{{z.last}}","source":"{{p0.id}}"}}
        ]
    }]})
}

fn facts() -> Vec<Fact> {
    let mut input = vec![
        Fact::new("root", "B", json!({})),
        Fact::new("root", "A", json!({})),
        Fact::new("extra", "E", json!({})),
        Fact::new("item", "2", json!({"active":true})),
        Fact::new("item", "0", json!({"active":false})),
        Fact::new("item", "1", json!({"active":true})),
        Fact::new("check", "1", json!({"owner":"B"})),
        Fact::new("check", "2", json!({"owner":"A"})),
    ];
    for (id, owner, item) in [
        ("A2", "A", "2"),
        ("B2z", "B", "2"),
        ("B1", "B", "1"),
        ("A1", "A", "1"),
        ("B2a", "B", "2"),
    ] {
        input.push(Fact::new("result", id, json!({"owner":owner,"item":item})));
    }
    input
}

#[test]
fn wide_rows_keep_prefix_candidate_and_field_order() -> Result<(), Error> {
    let order = [
        ("B", "2", "B2z"),
        ("B", "2", "B2a"),
        ("B", "1", "B1"),
        ("A", "2", "A2"),
        ("A", "1", "A1"),
    ];
    let mut keys = (0..63).map(|i| format!("p{i}")).collect::<Vec<_>>();
    keys.extend(["a", "i", "z"].map(String::from));
    keys.sort();
    for (policy, selected) in [(Policy::First, 1), (Policy::All, 5), (Policy::Priority, 5)] {
        let decision = Engine::build(definition(policy))?.execute(facts())?;
        assert_eq!(
            decision.stats,
            Stats {
                rules: 1,
                patterns: 68,
                visits: 147,
                bindings: 145,
                hits: 5,
                selected,
                actions: selected * 2,
                updates: selected,
                commands: selected,
                events: 0
            }
        );
        for (index, &(owner, item, id)) in order[..selected].iter().enumerate() {
            let row = &decision.matched[index].bindings;
            let command = &decision.commands[index];
            assert!(row.keys().eq(&keys));
            assert_eq!(row["z"].id, owner);
            assert_eq!(row["i"].id, item);
            assert_eq!(row["a"].id, id);
            assert_eq!(command.bindings, *row);
            assert_eq!(command.args, json!({"last":id,"source":"E"}));
            assert_eq!(decision.updates[index].id, owner);
        }
    }
    Ok(())
}

#[test]
fn all_logical_hits_count_before_unique_selection() -> Result<(), Error> {
    for (max, code) in [(4, Code::ResourceLimitExceeded), (5, Code::PolicyConflict)] {
        let mut limits = Limits::default();
        limits.run.max_hits = max;
        let engine = Compiler::with_limits(limits).compile(definition(Policy::Unique))?;
        let failure = engine.explain(facts()).expect_err("five matches conflict");
        assert_eq!(failure.error.code(), code);
        assert_eq!(failure.steps.last().unwrap().bindings, Some(5));
    }
    Ok(())
}

#[test]
fn first_still_checks_later_candidates_before_selection() -> Result<(), Error> {
    let mut patterns = prefix();
    patterns.push(json!({"type":"item","as":"i","where":"z.n / i.n > 0"}));
    let rule = json!({"schemaVersion":"1.0","id":"wide","policy":"first","rules":[
        {"id":"select","when":patterns,"then":[]}
    ]});
    for (visits, divisor, code, path) in [
        (65, 0, Code::ResourceLimitExceeded, "rules[0].when[64]"),
        (66, 0, Code::ExpressionEvaluation, "rules[0].when[64].where"),
        (66, 1, Code::ResourceLimitExceeded, "rules[0].when[64]"),
    ] {
        let mut limits = Limits::default();
        limits.run.max_visits = visits;
        limits.run.max_bindings = 1;
        limits.run.max_hits = 0;
        let engine = Compiler::with_limits(limits).compile(rule.clone())?;
        let error = engine
            .execute(vec![
                Fact::new("root", "r", json!({"n":1})),
                Fact::new("extra", "e", json!({})),
                Fact::new("item", "first", json!({"n":1})),
                Fact::new("item", "next", json!({"n":divisor})),
            ])
            .expect_err("late candidate must be visited");
        assert_eq!(error.code(), code);
        assert_eq!(error.path(), Some(path));
    }
    Ok(())
}
