use rules::{Compiler, Engine, Fact};
use serde_json::json;

#[test]
fn alpha_filter_preserves_candidate_and_binding_order() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_rules",
      "rules": [
        {
          "id": "active_order",
          "when": [
            { "type": "account", "as": "account" },
            {
              "type": "order",
              "as": "order",
              "where": "order.active == true"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::build(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("account", "account-1", json!({})),
            Fact::new("order", "order-skipped", json!({ "active": false })),
            Fact::new("order", "order-2", json!({ "active": true })),
            Fact::new("account", "account-2", json!({})),
            Fact::new("order", "order-1", json!({ "active": true })),
        ])
        .expect("rule should execute");

    let bindings = decision
        .matched
        .iter()
        .map(|matched| {
            (
                matched.bindings["account"].id.as_str(),
                matched.bindings["order"].id.as_str(),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(
        bindings,
        vec![
            ("account-1", "order-2"),
            ("account-1", "order-1"),
            ("account-2", "order-2"),
            ("account-2", "order-1"),
        ]
    );
}

#[test]
fn mixed_condition_retains_join_context() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_rules",
      "rules": [
        {
          "id": "account_order_join",
          "when": [
            { "type": "account", "as": "account" },
            {
              "type": "order",
              "as": "order",
              "where": "order.active == true && order.accountId == account.id"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::build(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("account", "account-1", json!({})),
            Fact::new(
                "order",
                "order-2",
                json!({ "accountId": "account-2", "active": true }),
            ),
            Fact::new("account", "account-2", json!({})),
            Fact::new(
                "order",
                "order-1",
                json!({ "accountId": "account-1", "active": true }),
            ),
        ])
        .expect("rule should execute");

    let bindings = decision
        .matched
        .iter()
        .map(|matched| {
            (
                matched.bindings["account"].id.as_str(),
                matched.bindings["order"].id.as_str(),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(
        bindings,
        vec![("account-1", "order-1"), ("account-2", "order-2")]
    );
}

#[test]
fn alpha_exists_reuses_result_and_preserves_short_circuit() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_rules",
      "rules": [
        {
          "id": "enabled_signal_exists",
          "when": [
            { "type": "account", "as": "account" },
            {
              "type": "signal",
              "as": "signal",
              "mode": "exists",
              "where": "signal.enabled"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let mut limits = rules::Limits::default();
    limits.run.max_visits = 3;
    limits.run.max_bindings = 2;
    let engine = Compiler::with_limits(limits)
        .compile(input)
        .expect("valid limits");
    let mut facts = vec![
        Fact::new("account", "account-1", json!({})),
        Fact::new("account", "account-2", json!({})),
        Fact::new("signal", "signal-enabled", json!({ "enabled": true })),
        Fact::new("signal", "signal-invalid", json!({ "enabled": 1 })),
    ];
    facts.insert(2, Fact::new("signal", "off", json!({"enabled":false})));
    let error = engine
        .execute(facts.clone())
        .expect_err("four visits exceed the limit");
    assert_eq!(error.code(), rules::error::Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("enabled_signal_exists"));
    assert_eq!(error.path(), Some("rules[0].when[1]"));
    assert_eq!(error.location().unwrap().path(), "matcher candidate visits");
    facts.remove(2);
    let decision = engine
        .execute(facts)
        .expect("two accounts share one witness visit");
    assert_eq!(decision.stats.visits, 3);
    assert_eq!(decision.matched.len(), 2);
    assert_eq!(decision.matched[0].bindings["account"].id, "account-1");
    assert_eq!(decision.matched[1].bindings["account"].id, "account-2");
    assert!(!decision.matched[0].bindings.contains_key("signal"));
}

#[test]
fn alpha_not_preserves_each_incoming_binding_when_no_candidate_matches() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_rules",
      "rules": [
        {
          "id": "no_blocked_signal",
          "when": [
            { "type": "account", "as": "account" },
            {
              "type": "signal",
              "as": "signal",
              "mode": "not",
              "where": "signal.blocked == true"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let engine = Engine::build(input).expect("rule should compile");
    let decision = engine
        .execute(vec![
            Fact::new("account", "account-1", json!({})),
            Fact::new("signal", "signal-1", json!({ "blocked": false })),
            Fact::new("account", "account-2", json!({})),
        ])
        .expect("not should preserve incoming bindings");

    assert_eq!(decision.matched.len(), 2);
    assert_eq!(decision.matched[0].bindings["account"].id, "account-1");
    assert_eq!(decision.matched[1].bindings["account"].id, "account-2");
    assert!(!decision.matched[0].bindings.contains_key("signal"));

    let blocked = engine
        .execute(vec![
            Fact::new("account", "account-1", json!({})),
            Fact::new("signal", "signal-1", json!({ "blocked": true })),
        ])
        .expect("not should execute");

    assert_eq!(blocked.matched.len(), 0);
}
