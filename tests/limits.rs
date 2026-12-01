use rules::{Cache, Engine, ErrorCode, Fact, Limits, evaluate_with_limits};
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
    let limits = Limits {
        max_expression_bytes: 4,
        ..Limits::default()
    };

    let error = Engine::from_json_with_limits(pattern_rules(Some("value.amount > 0")), limits)
        .expect_err("long expression must fail");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("limited_rule"));
    assert!(error.message().contains("expression bytes"));
}

#[test]
fn expression_tokens_are_bounded() {
    let limits = Limits {
        max_expression_tokens: 2,
        ..Limits::default()
    };

    let error = Engine::from_json_with_limits(pattern_rules(Some("value.amount > 0")), limits)
        .expect_err("token-heavy expression must fail");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert!(error.message().contains("expression tokens"));
}

#[test]
fn recursive_parser_nesting_is_bounded_before_descent() {
    let limits = Limits {
        max_expression_depth: 2,
        ..Limits::default()
    };

    let error = Engine::from_json_with_limits(pattern_rules(Some("(((true)))")), limits)
        .expect_err("deep grouping must fail");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert!(error.message().contains("parser nesting"));
}

#[test]
fn expression_ast_nodes_and_depth_are_bounded() {
    let node_limits = Limits {
        max_expression_nodes: 2,
        ..Limits::default()
    };
    let node_error = Engine::from_json_with_limits(pattern_rules(Some("1 + 2")), node_limits)
        .expect_err("large AST must fail");
    assert_eq!(node_error.code(), &ErrorCode::ResourceLimitExceeded);
    assert!(node_error.message().contains("AST nodes"));

    let depth_limits = Limits {
        max_expression_depth: 2,
        ..Limits::default()
    };
    let depth_error = Engine::from_json_with_limits(pattern_rules(Some("1 + 2 + 3")), depth_limits)
        .expect_err("deep AST must fail");
    assert_eq!(depth_error.code(), &ErrorCode::ResourceLimitExceeded);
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
    let limits = Limits {
        max_expression_nodes: 2,
        ..Limits::default()
    };

    let error = Engine::from_json_with_limits(input, limits)
        .expect_err("template expression must be bounded");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("template_rule"));
}

#[test]
fn execution_fact_count_is_bounded_before_memory_construction() {
    let limits = Limits {
        max_facts: 1,
        ..Limits::default()
    };
    let engine =
        Engine::from_json_with_limits(pattern_rules(None), limits).expect("rule should compile");

    let error = engine
        .execute(facts(2))
        .expect_err("fact count must exceed the execution limit");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), None);
    assert!(error.message().contains("facts"));
    assert!(error.message().contains("attempted 2"));
}

#[test]
fn aggregate_rule_limits_are_checked_before_compilation() {
    let limits = Limits {
        max_rules: 0,
        ..Limits::default()
    };
    let error = Engine::from_json_with_limits(pattern_rules(None), limits)
        .expect_err("rule count must exceed the compilation limit");
    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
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
    let error = Engine::from_json_with_limits(
        payloads,
        Limits {
            max_payloads: 0,
            ..Limits::default()
        },
    )
    .expect_err("payload count must be bounded");
    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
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
    let error = Engine::from_json_with_limits(
        vars,
        Limits {
            max_vars: 0,
            ..Limits::default()
        },
    )
    .expect_err("var count must be bounded");
    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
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
    let engine = Engine::from_json_with_limits(
        input,
        Limits {
            max_events: 0,
            ..Limits::default()
        },
    )
    .expect("rule should compile");

    let error = engine
        .execute(Fact::new("value", "value-1", json!({})))
        .expect_err("event output must be limited");
    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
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
    let limits = Limits {
        max_candidate_visits: 4,
        ..Limits::default()
    };
    let engine = Engine::from_json_with_limits(input, limits).expect("rule should compile");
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

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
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
    let limits = Limits {
        max_bindings: 4,
        ..Limits::default()
    };
    let engine = Engine::from_json_with_limits(input, limits).expect("rule should compile");

    let error = engine
        .execute(facts(3))
        .expect_err("Cartesian product must exceed the binding limit");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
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
    let limits = Limits {
        max_bindings: 4,
        ..Limits::default()
    };
    let engine = Engine::from_json_with_limits(input, limits).expect("rule should compile");

    let error = engine
        .execute(facts(3))
        .expect_err("successful joins must be bounded");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("join_rule"));
    assert!(error.message().contains("attempted 5"));
}

#[test]
fn aggregate_hits_are_bounded_before_first_policy() {
    let input = json!({
        "schemaVersion": "1.0",
        "id": "hit_rules",
        "hitPolicy": "first",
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
    let limits = Limits {
        max_bindings: 2,
        max_hits: 3,
        ..Limits::default()
    };
    let engine = Engine::from_json_with_limits(input, limits).expect("rule should compile");

    let error = engine
        .execute(facts(2))
        .expect_err("first policy must not hide excess matching");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("second_rule"));
    assert!(error.message().contains("hits"));
}

#[test]
fn cache_does_not_reuse_a_plan_across_compilation_limits() {
    let cache = Cache::new(4).expect("cache should be valid");
    let input = pattern_rules(Some("value.amount > 0"));

    Engine::from_json_cached(&input, &cache).expect("default compilation should succeed");
    let strict = Limits {
        max_expression_nodes: 2,
        ..Limits::default()
    };
    let error = Engine::from_json_cached_with_limits(&input, &cache, strict)
        .expect_err("strict construction must not reuse a permissive Plan");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    assert_eq!(cache.len(), 1);
}

#[test]
fn cached_plan_is_shared_across_execution_limits() {
    let cache = Cache::new(4).expect("cache should be valid");
    let input = pattern_rules(None);
    let strict = Limits {
        max_bindings: 1,
        ..Limits::default()
    };
    let permissive = Limits {
        max_bindings: 2,
        ..Limits::default()
    };

    let strict_engine = Engine::from_json_cached_with_limits(&input, &cache, strict)
        .expect("strict engine should compile");
    let permissive_engine = Engine::from_json_cached_with_limits(&input, &cache, permissive)
        .expect("permissive engine should reuse the Plan");

    assert_eq!(cache.len(), 1);
    assert_eq!(
        strict_engine
            .execute(facts(2))
            .expect_err("strict execution must fail")
            .code(),
        &ErrorCode::ResourceLimitExceeded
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
    let strict = Limits {
        max_candidate_visits: 1,
        max_bindings: 2,
        ..Limits::default()
    };
    let permissive = Limits {
        max_candidate_visits: 2,
        max_bindings: 2,
        ..Limits::default()
    };

    let strict_engine = Engine::from_json_cached_with_limits(&input, &cache, strict)
        .expect("strict engine should compile");
    let permissive_engine = Engine::from_json_cached_with_limits(&input, &cache, permissive)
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
    let decision = evaluate_with_limits(
        pattern_rules(None),
        Fact::new("value", "value-0", json!({ "group": "same" })),
        Limits::default(),
    )
    .expect("one-shot evaluation should work");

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
