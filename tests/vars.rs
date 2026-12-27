#[path = "vars/bytes.rs"]
mod bytes;

use rules::{Engine, Fact, error::Code};
use serde_json::json;

fn order(id: &str, qty: u64) -> Fact {
    Fact::new("order", id, json!({"qty":qty,"amount":30,"owner":"other"}))
}

fn engine(condition: &str) -> Engine {
    let input = json!({"schemaVersion":"1.0","id":"vars","rules":[{
        "id":"check","vars":[
            {"name":"price","expression":"o.amount / o.qty"},
            {"name":"large","expression":"price > 10"},
            {"name":"safe","expression":"o.qty == 0 || large"}
        ],
        "when":[{"type":"order","as":"o","where":condition}],
        "then":[{"type":"event","event":"seen","payload":{"ok":"{{safe}}"}}]
    }]});
    Engine::build(input.to_string()).unwrap()
}

#[test]
fn guards_skip_variables_and_cache_only_one_candidate() {
    for condition in ["o.qty != 0 && large", "o.qty != 0 && (false || large)"] {
        let decision = engine(condition)
            .execute(vec![order("zero", 0), order("one", 1), order("many", 6)])
            .unwrap();
        assert_eq!(decision.matched.len(), 1);
        assert_eq!(decision.matched[0].bindings["o"].id, "one");
    }
    let decision = engine("safe && exists(safe)")
        .execute(order("zero", 0))
        .unwrap();
    assert_eq!(decision.events[0].payload["ok"], true);
    let error = engine("exists(large)")
        .execute(order("zero", 0))
        .unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
}

#[test]
fn indexed_and_scanned_joins_skip_the_same_variables() {
    for key in ["o.owner", "o.data['owner']"] {
        let input = json!({"schemaVersion":"1.0","id":"join","rules":[{
            "id":"check","vars":[{"name":"price","expression":"o.amount / o.qty"}],
            "when":[{"type":"user","as":"u"},{"type":"order","as":"o","where":format!("{key} == u.id && price > 10")}],
            "then":[]
        }]});
        let decision = Engine::build(input.to_string())
            .unwrap()
            .execute(vec![
                Fact::new("user", "u1", json!({})),
                order("zero", 0),
                Fact::new("order", "ok", json!({"owner":"u1","qty":1,"amount":30})),
            ])
            .unwrap();
        assert_eq!(decision.matched.len(), 1);
        assert_eq!(decision.matched[0].bindings["o"].id, "ok");
    }
}

#[test]
fn action_scope_reads_the_latest_fact_and_skips_unused_vars() {
    let input = json!({"schemaVersion":"1.0","id":"actions","rules":[{
        "id":"check","vars":[{"name":"price","expression":"o.amount / o.qty"}],
        "when":[{"type":"order","as":"o"}],"then":[
            {"type":"assign","target":"o.qty","value":"2"},
            {"type":"event","event":"seen","payload":{"price":"{{price}}"}},
            {"type":"assign","target":"o.qty","value":"3"},
            {"type":"invoke","name":"save","args":{"price":"{{price}}"}}
        ]
    }]});
    let decision = Engine::build(input.to_string())
        .unwrap()
        .execute(order("zero", 0))
        .unwrap();
    assert_eq!(decision.events[0].payload["price"], 15.0);
    assert_eq!(decision.commands[0].args["price"], 10.0);
}

#[test]
fn long_dependency_chains_do_not_consume_the_call_stack() {
    let mut vars = vec![json!({"name":"v0","expression":"o.qty"})];
    for i in 1..1024 {
        vars.push(json!({"name":format!("v{i}"),"expression":format!("v{} + 1",i-1)}));
    }
    let input = json!({"schemaVersion":"1.0","id":"deep","rules":[{
        "id":"check","vars":vars,"when":[{"type":"order","as":"o","where":"v1023 == 1024"}],"then":[]
    }]});
    let decision = Engine::build(input.to_string())
        .unwrap()
        .execute(order("one", 1))
        .unwrap();
    assert_eq!(decision.matched.len(), 1);
}

#[test]
fn quantified_vars_are_visible_only_inside_their_pattern() {
    let mut input = json!({"schemaVersion":"1.0","id":"quantified","rules":[{
        "id":"check","vars":[{"name":"price","expression":"o.amount / o.qty"},{"name":"large","expression":"price > 10"}],
        "when":[{"type":"order","as":"o","mode":"exists","where":"o.qty != 0 && large"}],
        "then":[]
    }]});
    let decision = Engine::build(input.to_string())
        .expect("candidate is visible")
        .execute(vec![order("zero", 0), order("one", 1)])
        .expect("guarded division");
    assert_eq!(decision.matched.len(), 1);
    input["rules"][0]["then"] =
        json!([{"type":"event","event":"test","payload":{"ok":"{{large}}"}}]);
    let error = Engine::build(input.to_string()).expect_err("quantified candidate cannot escape");
    assert_eq!(error.code(), Code::UnknownExpressionReference);
}

#[test]
fn long_alias_chains_retain_each_declaration_and_its_direct_dependency() {
    let mut vars = vec![json!({"name":"v0","expression":"o.amount"})];
    for i in 1..1024 {
        vars.push(json!({"name":format!("v{i}"),"expression":format!("v{}",i-1)}));
    }
    let input = json!({"schemaVersion":"1.0","id":"aliases","rules":[{
        "id":"check","vars":vars,
        "when":[{"type":"order","as":"o","where":"v1023 == v0 && v1023 == 30"}],"then":[]
    }]});
    let engine = Engine::build(input.clone()).unwrap();
    let plan = engine.inspect();
    let declared = &plan.rules[0].vars;
    assert_eq!(declared.len(), 1024);
    assert_eq!(declared[1023].name, "v1023");
    assert_eq!(declared[1023].deps.reads, ["v1022"]);
    assert_eq!(engine.execute(order("a", 1)).unwrap().stats.hits, 1);

    let mut limits = rules::Limits::default();
    limits.compile.max_vars = 1023;
    let error = rules::Compiler::with_limits(limits)
        .validate(input)
        .unwrap_err();
    assert_eq!(error.path(), Some("rules[0].vars[1023]"));
}

#[test]
fn aliases_preserve_null_and_field_reads_keep_their_own_errors() {
    let mut input = json!({"schemaVersion":"1.0","id":"paths","rules":[{
        "id":"check","vars":[
            {"name":"value","expression":"o.missing"},
            {"name":"alias","expression":"value"},
            {"name":"child","expression":"alias.n"},
            {"name":"last","expression":"child"}
        ],
        "when":[{"type":"order","as":"o","where":
            "is_missing(o.missing) && exists(alias) && is_null(alias) && is_missing(alias.n) && is_null(last)"}],
        "then":[]
    }]});
    let engine = Engine::build(input.clone()).unwrap();
    assert_eq!(engine.execute(order("a", 1)).unwrap().stats.hits, 1);
    input["rules"][0]["vars"][0]["expression"] = json!("o.amount");
    input["rules"][0]["when"][0]["where"] = json!("exists(last)");
    let error = Engine::build(input)
        .unwrap()
        .execute(order("a", 1))
        .unwrap_err();
    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.path(), Some("rules[0].vars[2].expression"));
}

#[test]
fn presence_through_an_alias_checks_the_source_before_the_projection() {
    let input = json!({"schemaVersion":"1.0","id":"limits","rules":[{
        "id":"check","vars":[
            {"name":"source","expression":"o.items"},
            {"name":"alias","expression":"source"}
        ],
        "when":[{"type":"order","as":"o","where":"o.skip || exists(alias[0])"}],
        "then":[]
    }]});
    for (bytes, depth, resource) in [(6, 2, "value bytes"), (7, 1, "value depth")] {
        let mut limits = rules::Limits::default();
        limits.run.max_value_bytes = bytes;
        limits.run.max_value_depth = depth;
        let engine = rules::Compiler::with_limits(limits)
            .compile(input.clone())
            .unwrap();
        let fact = |skip| Fact::new("order", "a", json!({"items":[[123]],"skip":skip}));
        assert_eq!(engine.execute(fact(true)).unwrap().stats.hits, 1);
        let error = engine.execute(fact(false)).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.location().unwrap().path(), resource);
        assert_eq!(error.path(), Some("rules[0].vars[0].expression"));
    }
}
