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
fn old_scope_field_names_are_rejected() {
    let inputs = [
        json!({
            "schemaVersion": "1.0",
            "id": "old_payloads",
            "globals": [{"name": "minimum", "value": 1}],
            "rules": []
        }),
        json!({
            "schemaVersion": "1.0",
            "id": "old_vars",
            "rules": [{
                "id": "rule",
                "localParams": [{"name": "minimum", "expression": "1"}],
                "when": [{"type": "value", "as": "value"}],
                "then": []
            }]
        }),
    ];

    for input in inputs {
        let error = Engine::from_json(input.to_string())
            .expect_err("old scope field names must fail schema validation");
        assert_eq!(error.code(), &ErrorCode::InvalidSchema);
    }
}

#[test]
fn old_rule_field_names_are_rejected() {
    let inputs = [
        json!({
            "schemaVersion": "1.0",
            "id": "old_policy",
            "hitPolicy": "all",
            "rules": []
        }),
        json!({
            "schemaVersion": "1.0",
            "id": "old_rank",
            "rules": [{
                "id": "rule",
                "salience": 1,
                "when": [{"type": "value", "as": "value"}],
                "then": []
            }]
        }),
        json!({
            "schemaVersion": "1.0",
            "id": "old_mode",
            "rules": [{
                "id": "rule",
                "when": [{"type": "value", "as": "value", "cardinality": "one"}],
                "then": []
            }]
        }),
    ];

    for input in inputs {
        let error = Engine::from_json(input.to_string())
            .expect_err("old rule field names must fail schema validation");
        assert_eq!(error.code(), &ErrorCode::InvalidSchema);
    }
}

#[test]
fn duplicate_json_object_keys_are_rejected_before_overwrite() {
    let inputs = [
        r#"{"schemaVersion":"1.0","id":"x","rules":[],"metadata":{"key":1,"k\u0065y":2}}"#,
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
    for field in ["version", "name", "description", "mode", "policy"] {
        let mut input = minimal_rule_ir();
        input[field] = Value::Null;
        cases.push((format!("RuleSet.{field}"), input));
    }
    for field in ["name", "description", "enabled", "rank", "noLoop"] {
        let mut input = minimal_rule_ir();
        input["rules"][0][field] = Value::Null;
        cases.push((format!("Rule.{field}"), input));
    }
    for field in ["where", "mode"] {
        let mut input = minimal_rule_ir();
        input["rules"][0]["when"][0][field] = Value::Null;
        cases.push((format!("Pattern.{field}"), input));
    }

    let mut payload_type = minimal_rule_ir();
    payload_type["payloads"] = json!([{ "name": "minimum", "type": null, "value": 1 }]);
    cases.push(("Payload.type".to_owned(), payload_type));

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

    let decision = Engine::from_json(input.to_string())
        .expect("omitted defaults and nullable groups should compile")
        .execute(Fact::new("value", "value-1", json!({})))
        .expect("default one mode should execute");

    assert_eq!(decision.matched.len(), 1);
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

    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("order", "order-1", json!({ "status": "new" })))
        .expect("execution should succeed");

    assert_eq!(decision.matched.len(), 0);
    assert_eq!(decision.facts[0].data["status"], json!("new"));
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
fn previous_pattern_can_be_used_for_join() {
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

    let decision = Engine::from_json(input)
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

    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.matched[0].rule_id, "vip_order");
    assert_eq!(decision.matched[0].bindings["user"].id, "user-1");
    assert_eq!(decision.matched[0].bindings["order"].id, "order-1");
}

#[test]
fn unsupported_version_and_mode_are_rejected() {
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
