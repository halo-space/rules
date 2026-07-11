use rules::{Engine, ErrorCode, Fact};
use serde_json::{Value, json};

#[test]
fn misspelled_when_is_rejected_instead_of_becoming_unconditional() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        { "id": "dangerous", "whne": [], "then": [] }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("unknown field must fail");

    assert_eq!(error.code(), &ErrorCode::InvalidSchema);
}

#[test]
fn duplicate_json_object_keys_are_rejected_before_overwrite() {
    let inputs = [
        r#"
        {
          "schemaVersion": "1.0",
          "id": "first",
          "id": "second",
          "rules": []
        }
        "#,
        r#"
        {
          "schemaVersion": "1.0",
          "id": "duplicate_action",
          "rules": [{
            "id": "rule",
            "when": [{ "type": "order", "as": "order" }],
            "then": [{
              "type": "event",
              "event": "First",
              "event": "Second"
            }]
          }]
        }
        "#,
    ];

    for input in inputs {
        let error = Engine::from_json(input).expect_err("duplicate key must fail");
        assert_eq!(error.code(), &ErrorCode::InvalidSchema);
        assert!(error.message().contains("duplicate JSON object key"));
    }
}

#[test]
fn optional_non_null_fields_reject_explicit_null() {
    let mut cases = Vec::new();
    for field in ["version", "name", "description", "mode", "hitPolicy"] {
        let mut input = minimal_rule_ir();
        input[field] = Value::Null;
        cases.push((format!("RuleSet.{field}"), input));
    }
    for field in ["name", "description", "enabled", "salience", "noLoop"] {
        let mut input = minimal_rule_ir();
        input["rules"][0][field] = Value::Null;
        cases.push((format!("Rule.{field}"), input));
    }
    for field in ["where", "cardinality"] {
        let mut input = minimal_rule_ir();
        input["rules"][0]["when"][0][field] = Value::Null;
        cases.push((format!("Pattern.{field}"), input));
    }

    let mut event = minimal_rule_ir();
    event["rules"][0]["then"] = json!([{ "type": "event", "event": "Created", "payload": null }]);
    cases.push(("Event.payload".to_owned(), event));

    let mut invoke = minimal_rule_ir();
    invoke["rules"][0]["then"] = json!([{ "type": "invoke", "name": "risk.review", "args": null }]);
    cases.push(("Invoke.args".to_owned(), invoke));

    for (field, input) in cases {
        let error = Engine::from_json(input.to_string())
            .expect_err("explicit null must not become a missing field");

        assert_eq!(error.code(), &ErrorCode::InvalidSchema, "field: {field}");
    }
}

#[test]
fn omitted_fields_and_nullable_reserved_groups_remain_valid() {
    let mut input = minimal_rule_ir();
    input["rules"][0]["agendaGroup"] = Value::Null;
    input["rules"][0]["activationGroup"] = Value::Null;

    let output = Engine::from_json(input.to_string())
        .expect("omitted defaults and nullable groups should compile")
        .execute(Fact::new("value", "value-1", json!({})))
        .expect("default one cardinality should execute");

    assert_eq!(output.matched.len(), 1);
}

fn minimal_rule_ir() -> Value {
    json!({
        "schemaVersion": "1.0",
        "id": "strict_optional_fields",
        "rules": [{
            "id": "rule",
            "when": [{ "type": "value", "as": "value" }],
            "then": []
        }]
    })
}

#[test]
fn pattern_bindings_must_be_expression_identifiers() {
    for binding in ["order-item", "true", "9order", "order item"] {
        let input = format!(
            r#"
            {{
              "schemaVersion": "1.0",
              "id": "invalid_binding",
              "rules": [{{
                "id": "rule",
                "when": [{{ "type": "order", "as": "{binding}" }}],
                "then": []
              }}]
            }}
            "#
        );

        let error = Engine::from_json(input).expect_err("invalid binding must fail");
        assert_eq!(error.code(), &ErrorCode::InvalidSchema);
        assert_eq!(error.rule_id(), Some("rule"));
        assert!(error.message().contains("invalid pattern binding"));
    }
}

#[test]
fn empty_when_is_rejected() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        { "id": "unconditional", "when": [], "then": [] }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("empty when must fail");

    assert_eq!(error.code(), &ErrorCode::InvalidSchema);
    assert_eq!(error.rule_id(), Some("unconditional"));
}

#[test]
fn disabled_rule_does_not_match_or_execute_actions() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        {
          "id": "disabled",
          "enabled": false,
          "when": [{ "type": "order", "as": "order" }],
          "then": [
            { "type": "assign", "target": "order.status", "value": "'changed'" }
          ]
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("order", "order-1", json!({ "status": "new" })))
        .expect("execution should succeed");

    assert!(output.matched.is_empty());
    assert_eq!(output.facts[0].data["status"], json!("new"));
}

#[test]
fn disabled_rule_is_still_fully_validated() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        {
          "id": "disabled_but_invalid",
          "enabled": false,
          "when": [{ "type": "order", "as": "order", "where": "typo == null" }],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("disabled rules must remain valid");

    assert_eq!(error.code(), &ErrorCode::UnknownPatternReference);
}

#[test]
fn unknown_expression_reference_is_rejected() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        {
          "id": "typo",
          "when": [
            { "type": "order", "as": "order", "where": "ordr == null" }
          ],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("unknown reference must fail");

    assert_eq!(error.code(), &ErrorCode::UnknownPatternReference);
    assert_eq!(error.rule_id(), Some("typo"));
}

#[test]
fn multiple_unknown_references_report_the_first_source_occurrence() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "reference_rules",
      "rules": [
        {
          "id": "ordered_error",
          "when": [
            {
              "type": "value",
              "as": "value",
              "where": "z.amount == a.amount"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    for _ in 0..16 {
        let error = Engine::from_json(input).expect_err("unknown references must fail");
        assert_eq!(error.code(), &ErrorCode::UnknownPatternReference);
        assert!(error.message().contains("`z`"));
    }
}

#[test]
fn reference_to_later_pattern_is_rejected() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        {
          "id": "forward_reference",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id"
            },
            { "type": "user", "as": "user" }
          ],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("forward reference must fail");

    assert_eq!(error.code(), &ErrorCode::UnknownPatternReference);
}

#[test]
fn previous_pattern_can_be_used_for_multi_fact_join() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "join_rules",
      "rules": [
        {
          "id": "vip_order",
          "when": [
            { "type": "user", "as": "user", "where": "user.level == 'vip'" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id && order.amount >= 5000"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("join should compile")
        .execute(vec![
            Fact::new("user", "user-1", json!({ "level": "vip" })),
            Fact::new(
                "order",
                "order-1",
                json!({ "userId": "user-1", "amount": 6000 }),
            ),
        ])
        .expect("join should execute");

    assert_eq!(output.matched.len(), 1);
    assert_eq!(output.matched[0].rule_id, "vip_order");
    assert_eq!(output.matched[0].bindings["user"].id, "user-1");
    assert_eq!(output.matched[0].bindings["order"].id, "order-1");
}

#[test]
fn unsupported_schema_version_and_mode_are_rejected() {
    let version = r#"
    {
      "schemaVersion": "2.0",
      "id": "strict_rules",
      "rules": []
    }
    "#;
    let mode = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "mode": "stateful",
      "rules": []
    }
    "#;

    assert_eq!(
        Engine::from_json(version)
            .expect_err("unknown version must fail")
            .code(),
        &ErrorCode::InvalidSchema
    );
    assert_eq!(
        Engine::from_json(mode)
            .expect_err("stateful mode must fail")
            .code(),
        &ErrorCode::InvalidSchema
    );
}

#[test]
fn malformed_template_is_rejected_during_compilation() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        {
          "id": "bad_template",
          "when": [{ "type": "order", "as": "order" }],
          "then": [
            {
              "type": "event",
              "event": "Bad",
              "payload": { "id": "{{order.id" }
            }
          ]
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("template must compile eagerly");

    assert_eq!(error.code(), &ErrorCode::InvalidSchema);
    assert_eq!(error.rule_id(), Some("bad_template"));
}

#[test]
fn stray_template_closing_delimiter_before_expression_is_rejected() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_rules",
      "rules": [
        {
          "id": "bad_template_closing",
          "when": [{ "type": "order", "as": "order" }],
          "then": [{
            "type": "event",
            "event": "Invalid",
            "payload": { "message": "invalid }} {{order.id}}" }
          }]
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("stray closing delimiter must fail");

    assert_eq!(error.code(), &ErrorCode::InvalidSchema);
    assert_eq!(error.rule_id(), Some("bad_template_closing"));
    assert!(
        error
            .message()
            .contains("unexpected template closing delimiter")
    );
}

#[test]
fn fact_requires_identity_type_and_object_data() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "fact_rules",
      "rules": [
        {
          "id": "any_order",
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::from_json(input).expect("rule should compile");

    let error = engine
        .execute(Fact::new("order", "order-1", json!(42)))
        .expect_err("scalar fact data must fail");

    assert_eq!(error.code(), &ErrorCode::InvalidFact);
}

#[test]
fn duplicate_fact_identity_is_rejected() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "fact_rules",
      "rules": [
        {
          "id": "any_order",
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::from_json(input).expect("rule should compile");

    let error = engine
        .execute(vec![
            Fact::new("order", "order-1", json!({ "amount": 1 })),
            Fact::new("order", "order-1", json!({ "amount": 2 })),
        ])
        .expect_err("duplicate fact identity must fail");

    assert_eq!(error.code(), &ErrorCode::DuplicateFactId);
}

#[test]
fn fact_json_uses_canonical_type_field() {
    let fact = Fact::new("order", "order-1", json!({ "amount": 100 }));
    let value = serde_json::to_value(fact).expect("fact should serialize");

    assert_eq!(value["type"], json!("order"));
    assert!(value.get("factType").is_none());
}

#[test]
fn output_json_matches_public_contract() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "output_rules",
      "version": "1",
      "rules": [
        {
          "id": "match_order",
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        }
      ]
    }
    "#;
    let output = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("order", "order-1", json!({})))
        .expect("rule should execute");
    let value = serde_json::to_value(output).expect("output should serialize");

    assert_eq!(value["id"], json!("output_rules"));
    assert_eq!(value["version"], json!("1"));
    assert!(value.get("matched").is_some());
    assert!(value.get("updatedFacts").is_some());
    assert!(value.get("invocations").is_some());
    assert!(value.get("facts").is_some());
    assert!(value.get("rulesetId").is_none());
    assert!(value.get("success").is_none());
}

#[test]
fn ordered_comparison_preserves_large_integer_precision() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "number_rules",
      "rules": [
        {
          "id": "large_number",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.sequence > 9007199254740992"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new(
            "order",
            "order-1",
            json!({ "sequence": 9_007_199_254_740_993_u64 }),
        ))
        .expect("comparison should execute");

    assert_eq!(output.matched.len(), 1);
}

#[test]
fn numeric_equality_treats_integer_and_float_as_one_number_type() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "number_rules",
      "rules": [
        {
          "id": "equal_number",
          "when": [
            { "type": "value", "as": "value", "where": "value.number == 1.0" }
          ],
          "then": []
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("value", "value-1", json!({ "number": 1 })))
        .expect("comparison should execute");

    assert_eq!(output.matched.len(), 1);
}

#[test]
fn mixed_integer_float_comparison_preserves_large_integer_precision() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "number_rules",
      "rules": [
        {
          "id": "not_equal_after_f64_rounding",
          "when": [
            {
              "type": "value",
              "as": "value",
              "where": "value.number != 9007199254740992.0"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new(
            "value",
            "value-1",
            json!({ "number": 9_007_199_254_740_993_u64 }),
        ))
        .expect("comparison should execute");

    assert_eq!(output.matched.len(), 1);
}

#[test]
fn equality_rejects_values_of_different_types() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "type_rules",
      "rules": [
        {
          "id": "different_types",
          "when": [
            { "type": "value", "as": "value", "where": "value.number == '1'" }
          ],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("value", "value-1", json!({ "number": 1 })))
        .expect_err("cross-type equality must fail");

    assert_eq!(error.code(), &ErrorCode::ExpressionEvaluation);
    assert_eq!(error.rule_id(), Some("different_types"));
}

#[test]
fn action_error_path_uses_original_rule_sequence() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "path_rules",
      "rules": [
        {
          "id": "disabled",
          "enabled": false,
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        },
        {
          "id": "failing_action",
          "when": [{ "type": "order", "as": "order" }],
          "then": [
            { "type": "assign", "target": "order.nested.value", "value": "1" }
          ]
        }
      ]
    }
    "#;

    let error = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("order", "order-1", json!({ "nested": 1 })))
        .expect_err("invalid nested target must fail");

    assert_eq!(error.path(), Some("rules[1].then[0]"));
    assert_eq!(error.rule_id(), Some("failing_action"));
}

#[test]
fn function_arguments_participate_in_reference_validation() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "function_rules",
      "rules": [
        {
          "id": "unknown_function_argument",
          "when": [
            {
              "type": "user",
              "as": "user",
              "where": "string.contains(usr.name, 'risk')"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("unknown argument binding must fail");

    assert_eq!(error.code(), &ErrorCode::UnknownPatternReference);
    assert_eq!(error.rule_id(), Some("unknown_function_argument"));
}

#[test]
fn unknown_functions_and_invalid_arity_fail_compilation() {
    for expression in ["host.call(user.id)", "string.contains(user.name)"] {
        let input = format!(
            r#"
            {{
              "schemaVersion": "1.0",
              "id": "function_rules",
              "rules": [
                {{
                  "id": "invalid_function",
                  "when": [
                    {{ "type": "user", "as": "user", "where": "{expression}" }}
                  ],
                  "then": []
                }}
              ]
            }}
            "#
        );

        let error = Engine::from_json(input).expect_err("function must fail compilation");

        assert_eq!(error.code(), &ErrorCode::ExpressionParse);
        assert_eq!(error.rule_id(), Some("invalid_function"));
    }
}
