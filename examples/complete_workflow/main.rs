use std::error::Error;

use rules::{Cache, Engine, Fact, Limits, Output};
use serde_json::json;

const RULES: &str = include_str!("rules.json");
const FACTS: &str = include_str!("facts.json");

fn main() -> Result<(), Box<dyn Error>> {
    let facts: Vec<Fact> = serde_json::from_str(FACTS)?;
    let limits = Limits {
        max_facts: 1_000,
        max_candidate_visits: 100_000,
        max_bindings: 10_000,
        max_hits: 10_000,
        ..Limits::default()
    };

    let cache = Cache::new(32)?;
    let engine = Engine::from_json_cached_with_limits(RULES, &cache, limits)?;
    let reused = Engine::from_json_cached_with_limits(RULES, &cache, limits)?;
    assert_eq!(cache.len(), 1);

    let output = engine.execute(facts)?;
    verify_output(&output);
    consume_output(&output);

    let repeated = reused.execute(serde_json::from_str::<Vec<Fact>>(FACTS)?)?;
    assert_eq!(repeated.matched, output.matched);
    assert_eq!(repeated.facts, output.facts);

    println!(
        "\nFinal Output:\n{}",
        serde_json::to_string_pretty(&output)?
    );

    Ok(())
}

fn verify_output(output: &Output) {
    let matched = output
        .matched
        .iter()
        .map(|matched| matched.rule_id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(matched, vec!["evaluate_order_risk", "record_user_signal"]);
    assert_eq!(output.updated_facts.len(), 1);
    assert_eq!(output.events.len(), 2);
    assert_eq!(output.invocations.len(), 1);

    let order = output
        .facts
        .iter()
        .find(|fact| fact.fact_type == "order" && fact.id == "order-1")
        .expect("updated order should remain in Output.facts");
    assert_eq!(order.data["riskLevel"], json!("high"));
}

fn consume_output(output: &Output) {
    println!("matched rules:");
    for matched in &output.matched {
        println!("  {} -> {:?}", matched.rule_id, matched.bindings);
    }

    println!("events for the host event bus:");
    for event in &output.events {
        println!("  {} {}", event.name, event.payload);
    }

    println!("invocations for the host command dispatcher:");
    for invocation in &output.invocations {
        println!("  {} {}", invocation.name, invocation.args);
    }
}
