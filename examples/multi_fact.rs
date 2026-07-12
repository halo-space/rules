use std::error::Error;

use rules::{Engine, Fact};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "multi_fact_rules",
  "rules": [
    {
      "id": "large_tenant_order",
      "when": [
        { "type": "tenant", "as": "tenant" },
        {
          "type": "user",
          "as": "user",
          "where": "user.tenantId == tenant.id"
        },
        {
          "type": "order",
          "as": "order",
          "where": "order.tenantId == tenant.id && order.userKey == user.key && order.total >= 5000"
        }
      ],
      "then": []
    }
  ]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let decision = Engine::from_json(RULES)?.execute(vec![
        Fact::new("tenant", "tenant-a", json!({})),
        Fact::new(
            "user",
            "user-1",
            json!({ "tenantId": "tenant-a", "key": 1.0 }),
        ),
        Fact::new(
            "order",
            "order-2",
            json!({ "tenantId": "tenant-a", "userKey": 2.0, "total": 6000 }),
        ),
        Fact::new(
            "user",
            "user-2",
            json!({ "tenantId": "tenant-a", "key": 2 }),
        ),
        Fact::new(
            "order",
            "order-x",
            json!({ "tenantId": "tenant-b", "userKey": 1, "total": 10000 }),
        ),
        Fact::new(
            "order",
            "order-1",
            json!({ "tenantId": "tenant-a", "userKey": 1, "total": 7000 }),
        ),
    ])?;

    let bindings = decision
        .matched
        .iter()
        .map(|matched| {
            (
                matched.bindings["user"].id.as_str(),
                matched.bindings["order"].id.as_str(),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(bindings, vec![("user-1", "order-1"), ("user-2", "order-2")]);
    println!("matched bindings: {bindings:?}");

    Ok(())
}
