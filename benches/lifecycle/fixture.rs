use std::time::Duration;

use criterion::BenchmarkGroup;
use rules::Fact;
use serde_json::json;

pub(super) const SIZES: [usize; 2] = [100, 1_000];
pub(super) const UNRELATED_PATH_COUNTS: [usize; 2] = [10, 100];
pub(super) const CHECKPOINT_PATH_COUNTS: [usize; 3] = [10, 100, 1_000];
const USER_COUNT: usize = 32;

pub(super) const JOIN: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "lifecycle_benchmark",
  "rules": [{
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
  }]
}
"#;

pub(super) fn configure(group: &mut BenchmarkGroup<'_, criterion::measurement::WallTime>) {
    group.sample_size(20);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));
}

pub(super) fn facts(order_count: usize) -> Vec<Fact> {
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

pub(super) fn facts_with_noise(noise_count: usize) -> Vec<Fact> {
    let mut values = facts(100);
    values.reserve(noise_count);
    for index in 0..noise_count {
        values.push(Fact::new(
            "noise",
            format!("noise-{index}"),
            json!({ "value":index }),
        ));
    }
    values
}

pub(super) fn rules_with_unrelated_paths(count: usize) -> String {
    let mut document = serde_json::from_str::<serde_json::Value>(JOIN)
        .expect("benchmark rules should be valid JSON");
    let rules = document["rules"]
        .as_array_mut()
        .expect("benchmark rules should contain an array");
    rules.reserve(count);
    for index in 0..count {
        let fact_type = format!("noise_{index}");
        rules.push(json!({
            "id": format!("active_noise_{index}"),
            "when": [{
                "type": fact_type,
                "as": "noise",
                "cardinality": "exists",
                "where": "noise.active == true"
            }],
            "then": []
        }));
    }
    serde_json::to_string(&document).expect("benchmark rules should serialize")
}

pub(super) fn facts_with_unrelated_paths(count: usize) -> Vec<Fact> {
    let mut values = facts(100);
    values.reserve(count);
    for index in 0..count {
        values.push(Fact::new(
            format!("noise_{index}"),
            format!("noise-{index}"),
            json!({ "active":true }),
        ));
    }
    values
}
