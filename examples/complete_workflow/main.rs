use std::error::Error;

use rules::{Cache, Compiler, Decision, Fact, Limits};
use serde_json::json;

const RULES: &str = include_str!("rules.json");
const FACTS: &str = include_str!("facts.json");

fn main() -> Result<(), Box<dyn Error>> {
    let facts: Vec<Fact> = serde_json::from_str(FACTS)?;
    let mut limits = Limits::default();
    limits.run.max_facts = 1_000;
    limits.run.max_visits = 100_000;
    limits.run.max_bindings = 10_000;
    limits.run.max_hits = 10_000;

    let compiler = Compiler::with_limits(limits);
    let cache = Cache::new(32)?;
    let engine = compiler.compile_cached(RULES, &cache)?;
    let reused = compiler.compile_cached(RULES, &cache)?;
    assert_eq!(cache.len(), 1);

    let decision = engine.execute(facts)?;
    verify_decision(&decision);
    consume_decision(&decision);

    let repeated = reused.execute(serde_json::from_str::<Vec<Fact>>(FACTS)?)?;
    assert_eq!(repeated.matched, decision.matched);
    assert_eq!(repeated.facts, decision.facts);

    println!(
        "\nFinal Decision:\n{}",
        serde_json::to_string_pretty(&decision)?
    );

    Ok(())
}

fn verify_decision(decision: &Decision) {
    let matched = decision
        .matched
        .iter()
        .map(|matched| matched.rule_id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(matched, vec!["evaluate_order_risk", "record_user_signal"]);
    assert_eq!(decision.updates.len(), 1);
    assert_eq!(decision.events.len(), 2);
    assert_eq!(decision.commands.len(), 1);

    let order = decision
        .facts
        .iter()
        .find(|fact| fact.fact_type == "order" && fact.id == "order-1")
        .expect("updated order should remain in Decision.facts");
    assert_eq!(order.data["riskLevel"], json!("high"));
}

fn consume_decision(decision: &Decision) {
    println!("matched rules:");
    for matched in &decision.matched {
        println!("  {} -> {:?}", matched.rule_id, matched.bindings);
    }

    println!("events for the host event bus:");
    for event in &decision.events {
        println!("  {} {}", event.name, event.payload);
    }

    println!("commands for the host command dispatcher:");
    for command in &decision.commands {
        println!("  {} {}", command.name, command.args);
    }
}
