use rules::{Engine, ErrorCode, Fact};
use serde_json::json;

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

    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new(
            "order",
            "order-1",
            json!({ "sequence": 9_007_199_254_740_993_u64 }),
        ))
        .expect("comparison should execute");

    assert_eq!(decision.matched.len(), 1);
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

    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("value", "value-1", json!({ "number": 1 })))
        .expect("comparison should execute");

    assert_eq!(decision.matched.len(), 1);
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

    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new(
            "value",
            "value-1",
            json!({ "number": 9_007_199_254_740_993_u64 }),
        ))
        .expect("comparison should execute");

    assert_eq!(decision.matched.len(), 1);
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

#[test]
fn local_parameter_cannot_reference_a_future_pattern_binding() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "local_scope_rules",
      "rules": [{
        "id": "future_binding",
        "vars": [{"name": "threshold", "expression": "later.amount + 1"}],
        "when": [
          {"type": "order", "as": "order", "where": "order.amount >= threshold"},
          {"type": "order", "as": "later"}
        ],
        "then": []
      }]
    }
    "#;

    let error = Engine::from_json(input).expect_err("future binding must be rejected");
    assert_eq!(error.code(), &ErrorCode::UnknownPatternReference);
    assert_eq!(error.rule_id(), Some("future_binding"));
}
