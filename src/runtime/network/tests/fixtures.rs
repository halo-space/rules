pub(super) const SUPPORTED: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_network_rules",
      "rules": [
        {
          "id": "large_order",
          "salience": 10,
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.amount >= 100"
            }
          ],
          "then": []
        },
        {
          "id": "active_order",
          "salience": 5,
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.active == true"
            }
          ],
          "then": []
        },
        {
          "id": "vip_user",
          "salience": 1,
          "when": [
            {
              "type": "user",
              "as": "user",
              "where": "user.level == 'vip'"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

pub(super) const PRIORITY: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "priority_alpha_network_rules",
      "hitPolicy": "priority",
      "rules": [
        {
          "id": "large_order",
          "salience": 10,
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.amount >= 100"
            }
          ],
          "then": []
        },
        {
          "id": "active_order",
          "salience": 1,
          "when": [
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

pub(super) const STRICT_ORDER: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_alpha_network_rules",
      "rules": [
        {
          "id": "first_rule",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.first"
            }
          ],
          "then": []
        },
        {
          "id": "second_rule",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.second"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

pub(super) const MULTI_PATTERN: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "multi_pattern_rules",
      "rules": [
        {
          "id": "user_order",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id"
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
      "id": "exists_rules",
      "rules": [
        {
          "id": "has_order",
          "when": [
            {
              "type": "order",
              "as": "order",
              "cardinality": "exists"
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
      "id": "not_rules",
      "rules": [{
        "id": "has_no_order",
        "when": [{
          "type": "order",
          "as": "order",
          "cardinality": "not"
        }],
        "then": []
      }]
    }
    "#;

pub(super) const ALPHA_EXISTS: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_exists_rules",
      "rules": [{
        "id": "has_active_order",
        "when": [{
          "type": "order",
          "as": "order",
          "cardinality": "exists",
          "where": "order.active == true"
        }],
        "then": []
      }]
    }
    "#;

pub(super) const ALPHA_NOT: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_not_rules",
      "rules": [{
        "id": "has_no_blocked_order",
        "when": [{
          "type": "order",
          "as": "order",
          "cardinality": "not",
          "where": "order.blocked == true"
        }],
        "then": []
      }]
    }
    "#;

pub(super) const JOIN_EXISTS: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "join_exists_rules",
      "rules": [{
        "id": "user_with_active_order_product",
        "when": [
          { "type": "user", "as": "user" },
          {
            "type": "order",
            "as": "order",
            "cardinality": "exists",
            "where": "order.userId == user.id && order.active == true"
          },
          {
            "type": "product",
            "as": "product",
            "where": "product.userId == user.id"
          }
        ],
        "then": []
      }]
    }
    "#;

pub(super) const JOIN_NOT: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "join_not_rules",
      "rules": [{
        "id": "user_without_blocked_order",
        "when": [
          { "type": "user", "as": "user" },
          {
            "type": "order",
            "as": "order",
            "cardinality": "not",
            "where": "order.userId == user.id && order.blocked == true"
          },
          {
            "type": "product",
            "as": "product",
            "where": "product.userId == user.id"
          }
        ],
        "then": []
      }]
    }
    "#;

pub(super) const CONSECUTIVE_NOT: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "consecutive_not_rules",
      "rules": [{
        "id": "available_product",
        "when": [
          {
            "type": "order",
            "as": "order",
            "cardinality": "not",
            "where": "order.blocked == true"
          },
          {
            "type": "user",
            "as": "user",
            "cardinality": "not",
            "where": "user.banned == true"
          },
          { "type": "product", "as": "product" }
        ],
        "then": []
      }]
    }
    "#;

pub(super) const QUANTIFIED_ERROR: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "quantified_error_rules",
      "rules": [{
        "id": "enabled_user_order",
        "when": [
          { "type": "user", "as": "user" },
          {
            "type": "order",
            "as": "order",
            "cardinality": "exists",
            "where": "order.userId == user.id && order.enabled"
          }
        ],
        "then": []
      }]
    }
    "#;

pub(super) const LIMIT: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "limit_rules",
      "rules": [
        {
          "id": "all_orders",
          "when": [
            { "type": "order", "as": "order" }
          ],
          "then": []
        }
      ]
    }
    "#;

pub(super) const MIXED_JOIN: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "mixed_join_rules",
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

pub(super) const THREE_PATTERN: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "three_pattern_rules",
      "rules": [
        {
          "id": "account_user_order",
          "when": [
            { "type": "account", "as": "account" },
            {
              "type": "user",
              "as": "user",
              "where": "user.tenantId == account.id"
            },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id && order.tenantId == account.id"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

pub(super) const REPEATED_TYPE: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "repeated_type_rules",
      "rules": [
        {
          "id": "same_group_values",
          "when": [
            { "type": "value", "as": "left" },
            {
              "type": "value",
              "as": "right",
              "where": "right.group == left.group"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

pub(super) const ALPHA_AFTER_PATTERN: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "alpha_after_pattern_rules",
      "rules": [
        {
          "id": "enabled_value_pair",
          "when": [
            { "type": "value", "as": "left" },
            {
              "type": "value",
              "as": "right",
              "where": "right.enabled == true"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

pub(super) const ORDERED_ERROR: &str = r#"
    {
      "schemaVersion": "1.0",
      "id": "ordered_error_rules",
      "rules": [
        {
          "id": "first_rule",
          "when": [
            {
              "type": "user",
              "as": "user",
              "where": "user.kind"
            },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id && order.enabled"
            }
          ],
          "then": []
        },
        {
          "id": "second_rule",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id && order.enabled"
            }
          ],
          "then": []
        }
      ]
    }
    "#;
