use std::error::Error;

use rules::{Collector, Engine, ExecutionEvent, Fact};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "observed_rules",
  "rules": [{
    "id": "mark_review",
    "when": [{
      "type": "order",
      "as": "order",
      "where": "order.amount >= 10000"
    }],
    "then": [{
      "type": "event",
      "event": "ReviewRequired",
      "payload": {"orderId": "{{order.id}}"}
    }]
  }]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let engine = Engine::from_json(RULES)?;
    let mut collector = Collector::new();
    let decision = engine.execute_with_observer(
        Fact::new("order", "order-1", json!({"amount": 12_000})),
        &mut collector,
    )?;

    assert_eq!(decision.events.len(), 1);
    assert!(matches!(
        collector.events().first(),
        Some(ExecutionEvent::Start {
            rule_set_id,
            fact_count: 1
        }) if rule_set_id == "observed_rules"
    ));
    assert!(
        collector.events().iter().any(
            |event| matches!(event, ExecutionEvent::Hit { rule_id } if rule_id == "mark_review")
        )
    );
    assert!(collector.events().iter().any(|event| matches!(
        event,
        ExecutionEvent::Action {
            rule_id,
            action_index: 0
        } if rule_id == "mark_review"
    )));
    assert!(
        collector
            .events()
            .iter()
            .any(|event| matches!(event, ExecutionEvent::Complete { .. }))
    );

    println!("observer events: {:?}", collector.events());
    Ok(())
}
