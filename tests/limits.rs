use rules::{Cache, Compiler, Fact, Limits, error::Code};
use serde_json::{Value, json};

fn pattern_rules(where_expr: Option<&str>) -> String {
    let mut pattern = json!({ "type": "value", "as": "value" });
    if let Some(where_expr) = where_expr {
        pattern["where"] = Value::String(where_expr.to_owned());
    }

    json!({
        "schemaVersion": "1.0",
        "id": "limited_rules",
        "rules": [{
            "id": "limited_rule",
            "when": [pattern],
            "then": []
        }]
    })
    .to_string()
}

#[test]
fn expression_source_bytes_are_bounded() {
    let mut limits = Limits::default();
    limits.compile.max_expression_bytes = 4;

    let error = Compiler::with_limits(limits)
        .compile(pattern_rules(Some("value.amount > 0")))
        .expect_err("long expression must fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("limited_rule"));
    assert!(error.message().contains("expression bytes"));
}

#[test]
fn expression_tokens_are_bounded() {
    let mut limits = Limits::default();
    limits.compile.max_expression_tokens = 2;

    let error = Compiler::with_limits(limits)
        .compile(pattern_rules(Some("value.amount > 0")))
        .expect_err("token-heavy expression must fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("expression tokens"));
}

#[test]
fn recursive_parser_nesting_is_bounded_before_descent() {
    let mut limits = Limits::default();
    limits.compile.max_expression_depth = 2;

    let error = Compiler::with_limits(limits)
        .compile(pattern_rules(Some("(((true)))")))
        .expect_err("deep grouping must fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("parser nesting"));
}

#[test]
fn expression_ast_nodes_and_depth_are_bounded() {
    let mut node_limits = Limits::default();
    node_limits.compile.max_expression_nodes = 2;
    let node_error = Compiler::with_limits(node_limits)
        .compile(pattern_rules(Some("1 + 2")))
        .expect_err("large AST must fail");
    assert_eq!(node_error.code(), Code::ResourceLimitExceeded);
    assert!(node_error.message().contains("AST nodes"));

    let mut depth_limits = Limits::default();
    depth_limits.compile.max_expression_depth = 2;
    let depth_error = Compiler::with_limits(depth_limits)
        .compile(pattern_rules(Some("1 + 2 + 3")))
        .expect_err("deep AST must fail");
    assert_eq!(depth_error.code(), Code::ResourceLimitExceeded);
    assert!(depth_error.message().contains("AST depth"));
}

#[test]
fn action_template_expressions_use_the_same_limits() {
    let input = json!({
        "schemaVersion": "1.0",
        "id": "template_rules",
        "rules": [{
            "id": "template_rule",
            "when": [{ "type": "value", "as": "value" }],
            "then": [{
                "type": "event",
                "event": "Calculated",
                "payload": { "result": "{{ 1 + 2 }}" }
            }]
        }]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.compile.max_expression_nodes = 2;

    let error = Compiler::with_limits(limits)
        .compile(input)
        .expect_err("template expression must be bounded");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("template_rule"));
}

#[test]
fn execution_fact_count_is_bounded_before_memory_construction() {
    let mut limits = Limits::default();
    limits.run.max_facts = 1;
    let engine = Compiler::with_limits(limits)
        .compile(pattern_rules(None))
        .expect("rule should compile");

    let error = engine
        .execute(facts(2))
        .expect_err("fact count must exceed the execution limit");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), None);
    assert!(error.message().contains("facts"));
    assert!(error.message().contains("attempted 2"));
    assert_eq!(error.path(), Some("facts[1]"));
    assert_eq!(error.location().unwrap().path(), "facts");
    assert_eq!(error, engine.check(facts(2)).unwrap_err());
}

#[test]
fn aggregate_rule_limits_are_checked_before_compilation() {
    let mut limits = Limits::default();
    limits.compile.max_rules = 0;
    let error = Compiler::with_limits(limits)
        .compile(pattern_rules(None))
        .expect_err("rule count must exceed the compilation limit");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("rules"));
}

#[test]
fn scope_declaration_counts_are_bounded_before_expression_compilation() {
    let payloads = json!({
        "schemaVersion": "1.0",
        "id": "scope_limits",
        "payloads": [{"name": "minimum", "value": 1}],
        "rules": [{
            "id": "scope_rule",
            "when": [{"type": "value", "as": "value"}],
            "then": []
        }]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.compile.max_payloads = 0;
    let error = Compiler::with_limits(limits)
        .compile(payloads)
        .expect_err("payload count must be bounded");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("payloads"));

    let vars = json!({
        "schemaVersion": "1.0",
        "id": "scope_limits",
        "rules": [{
            "id": "scope_rule",
            "vars": [{"name": "minimum", "expression": "1"}],
            "when": [{"type": "value", "as": "value"}],
            "then": []
        }]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.compile.max_vars = 0;
    let error = Compiler::with_limits(limits)
        .compile(vars)
        .expect_err("var count must be bounded");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("vars"));
}

#[test]
fn output_limits_abort_execution_without_a_decision() {
    let input = json!({
        "schemaVersion": "1.0",
        "id": "output_limits",
        "rules": [{
            "id": "emit",
            "when": [{"type": "value", "as": "value"}],
            "then": [{"type": "event", "event": "one"}]
        }]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.run.max_events = 0;
    let engine = Compiler::with_limits(limits)
        .compile(input)
        .expect("rule should compile");

    let error = engine
        .execute(Fact::new("value", "value-1", json!({})))
        .expect_err("event output must be limited");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("events"));
}

#[test]
fn matcher_candidate_visits_are_bounded_across_patterns() {
    let input = json!({
        "schemaVersion": "1.0",
        "id": "visit_rules",
        "rules": [{
            "id": "visit_rule",
            "when": [
                { "type": "user", "as": "user" },
                {
                    "type": "order",
                    "as": "order",
                    "where": "order.active == true && order.userKey == user.key"
                }
            ],
            "then": []
        }]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.run.max_visits = 4;
    let engine = Compiler::with_limits(limits)
        .compile(input)
        .expect("rule should compile");
    let facts = vec![
        Fact::new("user", "user-1", json!({ "key": 1 })),
        Fact::new("user", "user-2", json!({ "key": 2 })),
        Fact::new("order", "order-1", json!({ "userKey": 1, "active": true })),
        Fact::new("order", "order-2", json!({ "userKey": 2, "active": true })),
        Fact::new("order", "order-3", json!({ "userKey": 3, "active": true })),
    ];

    let error = engine
        .execute(facts)
        .expect_err("fallback matching must exceed the candidate-visit limit");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("visit_rule"));
    assert!(error.message().contains("candidate visits"));
    assert!(error.message().contains("attempted 5"));
}

#[test]
fn cartesian_binding_expansion_is_bounded() {
    let input = json!({
        "schemaVersion": "1.0",
        "id": "cartesian_rules",
        "rules": [{
            "id": "cartesian_rule",
            "when": [
                { "type": "value", "as": "left" },
                { "type": "value", "as": "right" }
            ],
            "then": []
        }]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.run.max_bindings = 4;
    let engine = Compiler::with_limits(limits)
        .compile(input)
        .expect("rule should compile");

    let error = engine
        .execute(facts(3))
        .expect_err("Cartesian product must exceed the binding limit");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("cartesian_rule"));
    assert!(error.message().contains("partial bindings"));
}

#[test]
fn conditional_binding_growth_is_bounded_at_the_successful_push() {
    let input = json!({
        "schemaVersion": "1.0",
        "id": "join_rules",
        "rules": [{
            "id": "join_rule",
            "when": [
                { "type": "value", "as": "left" },
                {
                    "type": "value",
                    "as": "right",
                    "where": "right.group == left.group"
                }
            ],
            "then": []
        }]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.run.max_bindings = 4;
    let engine = Compiler::with_limits(limits)
        .compile(input)
        .expect("rule should compile");

    let error = engine
        .execute(facts(3))
        .expect_err("successful joins must be bounded");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("join_rule"));
    assert!(error.message().contains("attempted 5"));
}

#[test]
fn aggregate_hits_are_bounded_before_first_policy() {
    let input = json!({
        "schemaVersion": "1.0",
        "id": "hit_rules",
        "policy": "first",
        "rules": [
            {
                "id": "first_rule",
                "when": [{ "type": "value", "as": "value" }],
                "then": []
            },
            {
                "id": "second_rule",
                "when": [{ "type": "value", "as": "value" }],
                "then": []
            }
        ]
    })
    .to_string();
    let mut limits = Limits::default();
    limits.run.max_bindings = 2;
    limits.run.max_hits = 3;
    let engine = Compiler::with_limits(limits)
        .compile(input)
        .expect("rule should compile");

    let error = engine
        .execute(facts(2))
        .expect_err("first policy must not hide excess matching");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("second_rule"));
    assert!(error.message().contains("hits"));
}

#[test]
fn cache_does_not_reuse_a_plan_across_compilation_limits() {
    let cache = Cache::new(4).expect("cache should be valid");
    let input = pattern_rules(Some("value.amount > 0"));

    Compiler::new()
        .compile_cached(&input, &cache)
        .expect("default compilation should succeed");
    let mut strict = Limits::default();
    strict.compile.max_expression_nodes = 2;
    let error = Compiler::with_limits(strict)
        .compile_cached(&input, &cache)
        .expect_err("strict construction must not reuse a permissive Plan");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(cache.len(), 1);
}

#[test]
fn cached_plan_is_shared_across_execution_limits() {
    let cache = Cache::new(4).expect("cache should be valid");
    let input = pattern_rules(None);
    let mut strict = Limits::default();
    strict.run.max_bindings = 1;
    let mut permissive = Limits::default();
    permissive.run.max_bindings = 2;

    let strict_engine = Compiler::with_limits(strict)
        .compile_cached(&input, &cache)
        .expect("strict engine should compile");
    let permissive_engine = Compiler::with_limits(permissive)
        .compile_cached(&input, &cache)
        .expect("permissive engine should reuse the Plan");

    assert_eq!(cache.len(), 1);
    assert_eq!(
        strict_engine
            .execute(facts(2))
            .expect_err("strict execution must fail")
            .code(),
        Code::ResourceLimitExceeded
    );
    assert_eq!(
        permissive_engine
            .execute(facts(2))
            .expect("permissive execution should work")
            .matched
            .len(),
        2
    );
}

#[test]
fn candidate_visit_limits_do_not_split_cache_entries() {
    let cache = Cache::new(4).expect("cache should be valid");
    let input = pattern_rules(None);
    let mut strict = Limits::default();
    strict.run.max_visits = 1;
    strict.run.max_bindings = 2;
    let mut permissive = Limits::default();
    permissive.run.max_visits = 2;
    permissive.run.max_bindings = 2;

    let strict_engine = Compiler::with_limits(strict)
        .compile_cached(&input, &cache)
        .expect("strict engine should compile");
    let permissive_engine = Compiler::with_limits(permissive)
        .compile_cached(&input, &cache)
        .expect("permissive engine should reuse the Plan");

    assert_eq!(cache.len(), 1);
    let strict_error = strict_engine
        .execute(facts(2))
        .expect_err("strict execution must exceed candidate visits");
    assert!(strict_error.message().contains("candidate visits"));
    assert_eq!(
        permissive_engine
            .execute(facts(2))
            .expect("permissive execution should work")
            .matched
            .len(),
        2
    );
}

#[test]
fn one_shot_evaluation_accepts_explicit_limits() {
    let decision = Compiler::with_limits(Limits::default())
        .compile(pattern_rules(None))
        .expect("rule compilation should work")
        .execute(Fact::new("value", "value-0", json!({ "group": "same" })))
        .expect("evaluation should work");

    assert_eq!(decision.matched.len(), 1);
}

fn facts(count: usize) -> Vec<Fact> {
    (0..count)
        .map(|index| {
            Fact::new(
                "value",
                format!("value-{index}"),
                json!({ "group": "same", "amount": index }),
            )
        })
        .collect()
}

#[test]
fn decision_limit_counts_final_json_after_assign() {
    let input = json!({"schemaVersion":"1.0","id":"size","rules":[{
        "id":"reduce","when":[{"type":"order","as":"o"}],
        "then":[
            {"type":"assign","target":"o.text","value":"o.short"},
            {"type":"event","event":"changed","payload":{"text":"{{o.text}}"}},
            {"type":"invoke","name":"send","args":{"text":"{{o.text}}"}}
        ]
    }]})
    .to_string();
    let fact = Fact::new(
        "order",
        "a",
        json!({"text":"x".repeat(4096),"short":"\"\n\\界"}),
    );
    let execute = |max_decision_bytes| {
        let mut limits = Limits::default();
        limits.run.max_decision_bytes = max_decision_bytes;
        Compiler::with_limits(limits)
            .compile(&input)
            .expect("valid actions")
            .execute(fact.clone())
    };
    let expected = execute(usize::MAX).expect("unlimited decision");
    let bytes = serde_json::to_vec(&expected)
        .expect("serialized decision")
        .len();
    assert!(bytes < 4096);
    assert_eq!(execute(bytes).expect("inclusive boundary"), expected);
    let error = execute(bytes - 1).expect_err("one byte over");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(
        error.location().unwrap().phase(),
        rules::error::Phase::Limit
    );
}

#[test]
fn staged_outputs_stop_actions_before_completion() {
    use rules::observer::Event;

    let content = "x".repeat(512);
    for (action, path) in [
        (
            json!({"type":"event","event":"notice","payload":{"text":content}}),
            "rules[0].then[1].payload.text",
        ),
        (
            json!({"type":"invoke","name":"send","args":{"text":content}}),
            "rules[0].then[1].args.text",
        ),
        (
            json!({"type":"assign","target":"o.copy","value":"o.text"}),
            "rules[0].then[1]",
        ),
    ] {
        let input = json!({"schemaVersion":"1.0","id":"size","rules":[{
            "id":"repeat","when":[{"type":"order","as":"o"}],"then":vec![action;16]
        }]})
        .to_string();
        let mut limits = Limits::default();
        limits.run.max_decision_bytes = 1024;
        let engine = Compiler::with_limits(limits)
            .compile(input)
            .expect("valid repeated actions");
        let mut observer = rules::observer::Collector::new();
        let fact = Fact::new("order", "a", json!({"text":content}));
        let error = engine
            .execute_with_observer(fact, &mut observer)
            .expect_err("two items exceed the budget");
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.rule_id(), Some("repeat"));
        assert_eq!(error.path(), Some(path));
        assert_eq!(error.location().unwrap().path(), "decision bytes");
        assert!(matches!(
            observer.events(),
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

#[test]
fn oversized_match_stops_before_its_actions() {
    use rules::observer::Event;
    let input = json!({"schemaVersion":"1.0","id":"size","rules":[{
        "id":"check","when":[{"type":"order","as":"o"}],
        "then":[{"type":"assign","target":"o.result","value":"1 / 0"}]
    }]});
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 128;
    let engine = Compiler::with_limits(limits)
        .compile(input.to_string())
        .expect("valid rule");
    let mut observer = rules::observer::Collector::new();
    let error = engine
        .execute_with_observer(
            Fact::new("order", "x".repeat(128), json!({})),
            &mut observer,
        )
        .expect_err("match alone exceeds budget");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("check"));
    assert!(matches!(
        observer.events(),
        [Event::Start { .. }, Event::Hit { .. }, Event::Error { .. }]
    ));
}
