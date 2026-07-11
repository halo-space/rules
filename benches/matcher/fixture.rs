use std::time::Duration;

use rules::Fact;
use serde_json::json;

pub(super) const SIZES: [usize; 3] = [100, 1_000, 10_000];
pub(super) const USER_COUNT: usize = 32;
pub(super) const TENANT_COUNT: usize = 4;

pub(super) const ALPHA: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "alpha_benchmark",
  "rules": [
    {
      "id": "active_order",
      "when": [
        { "type": "order", "as": "order", "where": "order.active == true" }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) const INDEXED_STRING_JOIN: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_join_benchmark",
  "rules": [
    {
      "id": "active_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.userId == user.id && order.active == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) const INDEXED_NUMBER_JOIN: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_number_join_benchmark",
  "rules": [
    {
      "id": "active_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.userKey == user.key && order.active == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) const FALLBACK_NUMBER_JOIN: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "fallback_join_benchmark",
  "rules": [
    {
      "id": "active_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.active == true && order.userKey == user.key"
        }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) const INDEXED_COMPOSITE_JOIN: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_composite_join_benchmark",
  "rules": [
    {
      "id": "active_tenant_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.tenant == user.tenant && order.userKey == user.key && order.active == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) const INDEXED_SINGLE_COMPONENT_JOIN: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "indexed_single_component_join_benchmark",
  "rules": [
    {
      "id": "active_tenant_user_order",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.tenant == user.tenant && order.active == true && order.userKey == user.key"
        }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) const EXISTS: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "exists_benchmark",
  "rules": [
    {
      "id": "enabled_signal_exists",
      "when": [
        { "type": "account", "as": "account" },
        {
          "type": "signal",
          "as": "signal",
          "cardinality": "exists",
          "where": "signal.enabled == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) const NOT: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "not_benchmark",
  "rules": [
    {
      "id": "blocked_signal_absent",
      "when": [
        { "type": "account", "as": "account" },
        {
          "type": "signal",
          "as": "signal",
          "cardinality": "not",
          "where": "signal.blocked == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

pub(super) fn configure(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
) {
    group.sample_size(20);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));
}

pub(super) fn alpha_facts(size: usize) -> Vec<Fact> {
    (0..size)
        .map(|index| {
            Fact::new(
                "order",
                format!("order-{index}"),
                json!({ "active": index % 2 == 0 }),
            )
        })
        .collect()
}

pub(super) fn string_join_facts(order_count: usize) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(USER_COUNT + order_count);
    for key in 0..USER_COUNT {
        facts.push(Fact::new("user", format!("user-{key}"), json!({})));
    }
    for index in 0..order_count {
        let key = index % USER_COUNT;
        facts.push(Fact::new(
            "order",
            format!("order-{index}"),
            json!({ "userId": format!("user-{key}"), "active": index % 2 == 0 }),
        ));
    }
    facts
}

pub(super) fn number_join_facts(order_count: usize) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(USER_COUNT + order_count);
    for key in 0..USER_COUNT {
        facts.push(Fact::new(
            "user",
            format!("user-{key}"),
            json!({ "key": key }),
        ));
    }
    for index in 0..order_count {
        let key = index % USER_COUNT;
        facts.push(Fact::new(
            "order",
            format!("order-{index}"),
            json!({ "userKey": key, "active": index % 2 == 0 }),
        ));
    }
    facts
}

pub(super) fn composite_join_facts(order_count: usize) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(USER_COUNT + order_count);
    for key in 0..USER_COUNT {
        facts.push(Fact::new(
            "user",
            format!("user-{key}"),
            json!({
                "tenant": format!("tenant-{}", key % TENANT_COUNT),
                "key": key,
            }),
        ));
    }
    for index in 0..order_count {
        let key = index % USER_COUNT;
        facts.push(Fact::new(
            "order",
            format!("order-{index}"),
            json!({
                "tenant": format!("tenant-{}", key % TENANT_COUNT),
                "userKey": key,
                "active": index % 2 == 0,
            }),
        ));
    }
    facts
}

pub(super) fn signal_facts(size: usize, exists: bool) -> Vec<Fact> {
    let mut facts = Vec::with_capacity(size + 1);
    facts.push(Fact::new("account", "account-1", json!({})));
    for index in 0..size {
        facts.push(Fact::new(
            "signal",
            format!("signal-{index}"),
            json!({
                "enabled": exists && index + 1 == size,
                "blocked": false,
            }),
        ));
    }
    facts
}
